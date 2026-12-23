/**
 * Gera `src/generated/`, os testes de contrato e os módulos do `Cargo.toml` a
 * partir de `openapi/openapi.json` e `openapi/operations.json`.
 *
 * Uso: bash scripts/generate.sh (gera e formata).
 *
 * O texto gerado ainda passa pelo rustfmt (veja `scripts/generate.sh`).
 * Forma de esquema que o gerador não conhece é erro: melhor parar que adivinhar.
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

type Json = Record<string, any>;
interface Entry {
  method: string;
  path: string;
  namespace: string[];
  name: string;
  paginated: boolean;
}

const root = join(import.meta.dir, '..');
const spec: Json = JSON.parse(readFileSync(join(root, 'openapi/openapi.json'), 'utf8'));
const listing = JSON.parse(readFileSync(join(root, 'openapi/operations.json'), 'utf8'));
const entries: Entry[] = Array.isArray(listing) ? listing : listing.operations;
const schemas: Record<string, Json> = spec.components.schemas;

const fail = (message: string): never => {
  throw new Error(message);
};

// ---------------------------------------------------------------- nomes

const words = (text: string): string[] =>
  text
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean);
const snakeRaw = (text: string) => words(text).join('_').toLowerCase();
const pascal = (text: string) => words(text).map((word) => word[0]!.toUpperCase() + word.slice(1).toLowerCase()).join('');

const KEYWORDS = new Set(
  ('as async await break const continue dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return static ' +
    'struct trait true type unsafe use where while abstract become box do final macro override priv try typeof unsized virtual yield').split(' '),
);
const ident = (text: string) => (KEYWORDS.has(text) ? `r#${text}` : /^\d/.test(text) ? `v${text}` : text);
const snake = (text: string) => ident(snakeRaw(text));
const str = (text: string) => JSON.stringify(text).replace(/\\u([0-9a-f]{4})/gi, '\\u{$1}');

/** Campos de texto que nunca devem aparecer em `Debug`. */
const SECRET_FIELDS = new Set([
  'access_token', 'agent_token', 'api_key', 'captcha_token', 'card_token', 'challenge_token', 'choice_token', 'client_secret',
  'current_password', 'cvv', 'device_token', 'guest_token', 'ingress_token', 'mfa_challenge_token', 'new_password', 'password', 'pin',
  'recovery_code', 'refresh_token', 'secret', 'session_token', 'supervisor_pin', 'token', 'totp_code', 'totp_secret', 'totp_uri',
  'verification_token',
]);

// ---------------------------------------------------------------- documentação

function doc(parts: Array<string | undefined>, indent = ''): string {
  const text = parts.filter((part) => part && part.trim()).join('\n\n');
  if (!text) return '';
  let fenced = false;
  return text
    .replace(/\r/g, '')
    .split('\n')
    .map((line) => {
      let out = line.trimEnd();
      if (/^\s*```/.test(out)) {
        out = fenced ? '```' : '```text';
        fenced = !fenced;
      } else if (!fenced) {
        out = out.replace(/^\s{4,}/, '  ').replace(/\t/g, ' ');
      }
      return `${indent}///${out ? ` ${out}` : ''}\n`;
    })
    .join('');
}

// ---------------------------------------------------------------- esquemas

const refName = (schema: Json): string => schema.$ref.split('/').pop()!;

/** Segue um esquema que é só um apelido de outro. */
function resolve(name: string): string {
  const schema = schemas[name] ?? fail(`esquema inexistente: ${name}`);
  return schema.$ref ? resolve(refName(schema)) : name;
}

function* refs(value: unknown): Generator<string> {
  if (Array.isArray(value)) for (const item of value) yield* refs(item);
  else if (value && typeof value === 'object') {
    for (const [key, inner] of Object.entries(value)) {
      if (key === '$ref' && typeof inner === 'string') yield resolve(inner.split('/').pop()!);
      else if (key !== 'discriminator') yield* refs(inner);
    }
  }
}

const reachCache = new Map<string, Set<string>>();
function reach(name: string): Set<string> {
  const cached = reachCache.get(name);
  if (cached) return cached;
  const out = new Set([name]);
  reachCache.set(name, out);
  for (const inner of refs(schemas[name])) for (const item of reach(inner)) out.add(item);
  return out;
}

/** Separa `null` do resto. */
function split(schema: Json): { schema: Json; nullable: boolean } {
  if (Array.isArray(schema.type)) {
    const types = schema.type.filter((type: string) => type !== 'null');
    if (types.length !== 1) fail(`tipo múltiplo: ${JSON.stringify(schema.type)}`);
    return { schema: { ...schema, type: types[0] }, nullable: types.length !== schema.type.length };
  }
  if (schema.oneOf) {
    const rest = schema.oneOf.filter((item: Json) => item.type !== 'null');
    if (rest.length !== schema.oneOf.length && rest.length === 1) {
      const inner = split(rest[0]);
      return { schema: { ...inner.schema, description: schema.description ?? inner.schema.description }, nullable: true };
    }
  }
  if (schema.allOf?.length === 1) return split({ ...schema.allOf[0], description: schema.description ?? schema.allOf[0].description });
  return { schema, nullable: false };
}

interface Rust {
  type: string;
  /** Módulo de `crate::wire` que lê e escreve o valor. */
  wire?: 'exact' | 'decimal_or_empty';
}

function rust(input: Json, field = ''): Rust {
  const { schema, nullable } = split(input);
  const base = rustBase(schema, field);
  return nullable ? { type: `Option<${base.type}>`, wire: base.wire } : base;
}

function rustBase(schema: Json, field: string): Rust {
  if (schema.$ref) {
    const name = resolve(refName(schema));
    if (name === 'DecimalText') return { type: 'Decimal', wire: 'exact' };
    if (name === 'DecimalTextOrEmpty') return { type: 'Decimal', wire: 'decimal_or_empty' };
    return { type: name };
  }
  // Conjunto aberto: valor conhecido ou qualquer texto. O texto cobre os dois.
  if (schema.anyOf) return { type: 'String' };
  switch (schema.type) {
    case undefined:
      if (schema.oneOf || schema.allOf || schema.properties) fail(`forma inline sem tipo em ${field}: ${JSON.stringify(schema).slice(0, 200)}`);
      return { type: 'Value' };
    case 'string':
      switch (schema.format) {
        case 'decimal':
          return { type: 'Decimal', wire: 'exact' };
        case 'date-time':
          return { type: 'DateTime<Utc>' };
        case 'date':
          return { type: 'NaiveDate' };
        default:
          return { type: schema.format === 'password' || SECRET_FIELDS.has(field) ? 'Secret' : 'String' };
      }
    case 'integer':
      return schema.format === 'int64' ? { type: 'i64', wire: 'exact' } : { type: 'i32' };
    case 'number':
      return { type: 'f64' };
    case 'boolean':
      return { type: 'bool' };
    case 'array': {
      const item = rust(schema.items ?? {});
      if (item.wire && item.type !== 'i64' && item.type !== 'Decimal') fail(`lista de ${item.type} em ${field}`);
      if (item.wire === 'decimal_or_empty') fail(`lista de decimal vazio em ${field}`);
      return { type: `Vec<${item.type}>`, wire: item.wire };
    }
    case 'object': {
      if (schema.properties) fail(`objeto inline em ${field}`);
      const extra = schema.additionalProperties;
      if (extra && typeof extra === 'object' && Object.keys(extra).length > 0) {
        const value = rust(extra);
        if (value.wire && value.type !== 'i64' && value.type !== 'Decimal') fail(`mapa de ${value.type} em ${field}`);
        return { type: `BTreeMap<String, ${value.type}>`, wire: value.wire };
      }
      return { type: 'Map<String, Value>' };
    }
    default:
      return fail(`tipo desconhecido em ${field}: ${schema.type}`);
  }
}

// ---------------------------------------------------------------- operações

interface Param {
  name: string;
  required: boolean;
  schema: Json;
  description?: string;
}
type BodyKind = 'json' | 'form' | 'binary' | 'multipart';
type ReplyKind = 'json' | 'json_or_empty' | 'text' | 'raw' | 'empty';
interface Operation extends Entry {
  raw: Json;
  pathParams: Param[];
  query: Param[];
  headers: Param[];
  body?: { kind: BodyKind; schema: Json; required: boolean };
  reply: { kind: ReplyKind; schema?: Json };
}

function readOperation(entry: Entry): Operation {
  const raw: Json = spec.paths[entry.path]?.[entry.method.toLowerCase()] ?? fail(`fora da especificação: ${entry.method} ${entry.path}`);
  const inPath = [...entry.path.matchAll(/\{([^}]+)\}/g)].map((match) => match[1]!);
  const params: Json[] = raw.parameters ?? [];
  const pathParams = inPath.map((name) => {
    const param = params.find((item) => item.in === 'path' && item.name === name);
    return { name, required: true, schema: param?.schema ?? { type: 'string' }, description: param?.description };
  });
  // Parâmetro marcado como de rota que a rota não tem vai para a query, opcional.
  const query = params
    .filter((item) => item.in === 'query' || (item.in === 'path' && !inPath.includes(item.name)))
    .map((item) => ({ name: item.name, required: item.in === 'query' && item.required === true, schema: item.schema ?? { type: 'string' }, description: item.description }));
  const headers = params
    .filter((item) => item.in === 'header')
    .map((item) => ({ name: item.name, required: item.required === true, schema: item.schema, description: item.description }));

  let body: Operation['body'];
  if (raw.requestBody) {
    const [mime, media] = Object.entries<Json>(raw.requestBody.content)[0]!;
    if (Object.keys(raw.requestBody.content).length !== 1) fail(`corpo com vários tipos: ${entry.path}`);
    const kinds: Record<string, BodyKind> = {
      'application/json': 'json',
      'application/x-www-form-urlencoded': 'form',
      'application/octet-stream': 'binary',
      'multipart/form-data': 'multipart',
    };
    const { schema, nullable } = split(media.schema ?? {});
    body = { kind: kinds[mime] ?? fail(`corpo ${mime} em ${entry.path}`), schema, required: raw.requestBody.required === true && !nullable };
  }
  return { ...entry, raw, pathParams, query, headers, body, reply: readReply(entry, raw) };
}

function readReply(entry: Entry, raw: Json): Operation['reply'] {
  const good = Object.entries<Json>(raw.responses).filter(([status]) => status[0] === '2');
  const redirects = Object.keys(raw.responses).some((status) => status[0] === '3' && status !== '304');
  if (redirects) return { kind: 'raw' };
  if (good.length === 0) fail(`sem resposta de sucesso: ${entry.method} ${entry.path}`);
  const medias = good.map(([, response]) => Object.entries<Json>(response.content ?? {}));
  const filled = medias.filter((media) => media.length > 0);
  if (filled.length === 0) return { kind: good.some(([status]) => ['202', '204', '205'].includes(status)) ? 'empty' : 'raw' };
  const mimes = new Set(filled.flat().map(([mime]) => mime));
  const shapes = new Set(filled.flat().map(([, media]) => JSON.stringify(media.schema)));
  if (mimes.size > 1) return { kind: 'raw' };
  const [mime] = [...mimes];
  if (mime !== 'application/json') return { kind: /^text\/(plain|csv|xml)$/.test(mime!) ? 'text' : 'raw' };
  if (shapes.size > 1) fail(`respostas de formas diferentes: ${entry.method} ${entry.path}`);
  const schema = filled[0]![0]![1].schema ?? {};
  if (schema.$ref && isEmptyObject(schemas[resolve(refName(schema))]!)) return { kind: 'empty' };
  return { kind: filled.length < good.length ? 'json_or_empty' : 'json', schema };
}

const isEmptyObject = (schema: Json) => schema.type === 'object' && !schema.properties && !(schema.additionalProperties && typeof schema.additionalProperties === 'object');

const operations = entries.map(readOperation);
const listed = new Set(entries.map((entry) => `${entry.method.toLowerCase()} ${entry.path}`));
for (const [path, item] of Object.entries<Json>(spec.paths)) {
  for (const method of ['get', 'post', 'put', 'patch', 'delete', 'head']) {
    if (item[method] && !listed.has(`${method} ${path}`)) fail(`rota sem nome em operations.json: ${method} ${path}`);
  }
}
const modules = [...new Set(operations.map((operation) => operation.namespace[0]!))].sort();

// Em que módulos cada tipo aparece, e quais viajam em requisição.
const usedBy = new Map<string, Set<string>>();
const requestTypes = new Set<string>();
for (const operation of operations) {
  const module = operation.namespace[0]!;
  const touch = (value: unknown, request: boolean) => {
    for (const name of refs(value)) {
      for (const inner of reach(name)) {
        usedBy.set(inner, (usedBy.get(inner) ?? new Set()).add(module));
        if (request) requestTypes.add(inner);
      }
    }
  };
  touch([operation.pathParams, operation.query, operation.body?.schema], true);
  touch(operation.reply.schema, false);
}
for (const text of ['DecimalText', 'DecimalTextOrEmpty']) usedBy.delete(text);

const pages = new Map<string, string | undefined>();
for (const operation of operations.filter((item) => item.paginated)) {
  const name = operation.reply.schema?.$ref ? resolve(refName(operation.reply.schema)) : fail(`página sem nome: ${operation.path}`);
  const props: Json = schemas[name]!.properties;
  const arrays = Object.keys(props).filter((key) => split(props[key]).schema.type === 'array');
  pages.set(name, arrays.includes('items') ? 'items' : arrays.length === 1 ? arrays[0] : undefined);
}

// ---------------------------------------------------------------- tipos

interface Field {
  json: string;
  rust: string;
  type: string;
  inner: string;
  kind: 'required' | 'null' | 'optional' | 'nullable';
  attrs: string[];
  description?: string;
}

function fieldsOf(schema: Json, request: boolean, skip?: string): Field[] {
  const required = new Set<string>(schema.required ?? []);
  const seen = new Set<string>();
  return Object.entries<Json>(schema.properties ?? {})
    .filter(([json]) => json !== skip)
    .map(([json, value]) => {
      const { schema: inner, nullable } = split(value);
      const base = rustBase(inner, json);
      const name = snake(json);
      if (seen.has(name)) fail(`campo repetido: ${name}`);
      seen.add(name);
      const serde: string[] = [];
      if (snakeRaw(json) !== json) serde.push(`rename = ${str(json)}`);
      let kind: Field['kind'] = required.has(json) ? (nullable ? 'null' : 'required') : nullable && request ? 'nullable' : 'optional';
      let wire = base.wire;
      if (base.type === 'Value' && kind === 'nullable') kind = 'optional';
      if (wire === 'decimal_or_empty') {
        if (kind === 'required') kind = 'null';
        else wire = 'exact';
      }
      const type = kind === 'required' ? base.type : kind === 'nullable' ? `Nullable<${base.type}>` : `Option<${base.type}>`;
      if (wire && /^(Vec|BTreeMap)</.test(base.type) && type !== base.type) fail(`coleção opcional de ${base.type}: ${json}`);
      if (kind === 'nullable') serde.push('default', 'skip_serializing_if = "Nullable::is_absent"');
      if (kind === 'optional') serde.push('default', 'skip_serializing_if = "Option::is_none"');
      if (kind === 'null' && wire) serde.push('default');
      if (wire) serde.push(`with = "crate::wire::${wire}"`);
      return {
        json,
        rust: name,
        type,
        inner: base.type,
        kind,
        attrs: serde.length ? [`#[serde(${serde.join(', ')})]`] : [],
        description: value.description ?? inner.description,
      };
    });
}

/** Parâmetro de função que recebe o tipo com a conversão mais cômoda. */
function argument(type: string): { type: string; convert: (value: string) => string } {
  const list = /^Vec<(.+)>$/.exec(type);
  if (type === 'String' || type === 'Secret') return { type: `impl Into<${type}>`, convert: (value) => `${value}.into()` };
  if (list) return { type: `impl IntoIterator<Item = impl Into<${list[1]}>>`, convert: (value) => `${value}.into_iter().map(Into::into).collect()` };
  return { type, convert: (value) => value };
}

/** Acima disto, `new` recebe os campos obrigatórios com nome. */
const MAX_POSITIONAL = 5;

function emitStruct(name: string, schema: Json, request: boolean, skip?: string): string {
  const fields = fieldsOf(schema, request, skip);
  const required = fields.filter((field) => field.kind === 'required');
  const rest = fields.filter((field) => field.kind !== 'required');
  const derives = ['Debug', 'Clone', 'PartialEq', 'Serialize', 'Deserialize'];
  if (required.length === 0) derives.push('Default');
  let out = doc([schema.description?.trim() || `Objeto \`${name}\` da API.`]);
  out += `#[derive(${derives.join(', ')})]\n#[non_exhaustive]\npub struct ${name} {\n`;
  for (const field of fields) {
    out += doc([field.description?.trim() || `Campo \`${field.json}\`.`], '    ');
    for (const attr of field.attrs) out += `    ${attr}\n`;
    out += `    pub ${field.rust}: ${field.type},\n`;
  }
  out += '}\n\n';
  if (!request) return out;

  const empty = (field: Field) => `${field.rust}: ${field.kind === 'nullable' ? 'Nullable::Absent' : 'None'}`;
  out += `impl ${name} {\n`;
  if (required.length > MAX_POSITIONAL) {
    if (schemas[`${name}Required`]) fail(`nome já usado: ${name}Required`);
    out += `    /// Com os campos obrigatórios.\n    #[inline]\n    pub fn new(required: ${name}Required) -> Self {\n        Self { ${[...required.map((field) => `${field.rust}: required.${field.rust}`), ...rest.map(empty)].join(', ')} }\n    }\n\n`;
  } else {
    const args = required.map((field) => `${field.rust}: ${argument(field.type).type}`).join(', ');
    const inits = [
      ...required.map((field) => {
        const value = argument(field.type).convert(field.rust);
        return value === field.rust ? field.rust : `${field.rust}: ${value}`;
      }),
      ...rest.map(empty),
    ];
    out += `    /// ${required.length ? 'Com os campos obrigatórios.' : 'Sem nenhum campo preenchido.'}\n    #[inline]\n    pub fn new(${args}) -> Self {\n        Self { ${inits.join(', ')} }\n    }\n\n`;
  }
  for (const field of rest) {
    const arg = field.kind === 'nullable' ? { type: `impl Into<Nullable<${field.inner}>>`, convert: (value: string) => `${value}.into()` } : argument(field.inner);
    const value = arg.convert(field.rust);
    out += `    /// Preenche \`${field.json}\`.\n    #[must_use]\n    #[inline]\n    pub fn ${field.rust}(mut self, ${field.rust}: ${arg.type}) -> Self {\n        self.${field.rust} = ${field.kind === 'nullable' ? value : `Some(${value})`};\n        self\n    }\n\n`;
  }
  out += '}\n\n';
  if (required.length > MAX_POSITIONAL) {
    out += `/// Campos obrigatórios de [\`${name}\`].\n#[derive(Debug, Clone, PartialEq)]\npub struct ${name}Required {\n`;
    for (const field of required) out += `${doc([field.description?.trim() || `Campo \`${field.json}\`.`], '    ')}    pub ${field.rust}: ${field.type},\n`;
    out += '}\n\n';
  }
  return out;
}

function emitEnum(name: string, schema: Json): string {
  const seen = new Set<string>(['Unrecognized']);
  const variants = schema.enum
    .filter((value: unknown) => value !== null)
    .map((value: string) => {
      let variant = pascal(value) || (value === '' ? 'Empty' : fail(`valor sem nome em ${name}: ${value}`));
      if (/^\d/.test(variant)) variant = `V${variant}`;
      if (variant === 'Self') variant = 'SelfValue';
      while (seen.has(variant)) variant += '_';
      seen.add(variant);
      return `        ${variant} = ${str(value)},\n`;
    });
  return `string_enum! {\n${doc([schema.description?.trim() || `Valores de \`${name}\`.`], '    ')}    pub enum ${name} {\n${variants.join('')}    }\n}\n\n`;
}

function emitUnion(name: string, schema: Json, request: boolean): string {
  const head = doc([schema.description?.trim() || `Formas de \`${name}\`.`]);
  const tag: string | undefined = schema.discriminator?.propertyName;
  if (tag) {
    const tags = new Map<string, string>();
    for (const [value, target] of Object.entries<string>(schema.discriminator.mapping ?? {})) tags.set(target.split('/').pop()!, value);
    let extra = '';
    const variants = schema.oneOf.map((option: Json) => {
      if (option.$ref) {
        const target = refName(option);
        const value = tags.get(target) ?? fail(`variante sem marca: ${name}/${target}`);
        return `        ${pascal(value)}(${resolve(target)}) = ${str(value)},\n`;
      }
      const value: string = option.properties?.[tag]?.enum?.[0] ?? fail(`variante sem marca em ${name}`);
      const inner = name + pascal(value);
      if (schemas[inner]) fail(`nome já usado: ${inner}`);
      extra += emitStruct(inner, option, request, tag);
      return `        ${pascal(value)}(${inner}) = ${str(value)},\n`;
    });
    return `${extra}tagged_union! {\n${doc([schema.description?.trim() || `Formas de \`${name}\`.`], '    ')}    pub enum ${name} by ${str(tag)} {\n${variants.join('')}    }\n}\n\n`;
  }
  const derive = '#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n#[allow(clippy::large_enum_variant)]\n';
  const options: Json[] = schema.oneOf;
  // Objetos de uma chave só: a chave diz qual é a forma.
  if (options.every((option) => option.type === 'object' && Object.keys(option.properties ?? {}).length === 1)) {
    const variants = options.map((option) => {
      const [[key, value]] = Object.entries<Json>(option.properties) as [[string, Json]];
      return `${doc([value.description], '    ')}    #[serde(rename = ${str(key)})]\n    ${pascal(key)}(${rust(value).type}),\n`;
    });
    return `${head}${derive}pub enum ${name} {\n${variants.join('')}}\n\n`;
  }
  const variants = options.map((option) => {
    const type = rust(option);
    if (type.wire) fail(`união com ${type.type} em ${name}`);
    const variant = option.$ref ? type.type : ({ String: 'Text', bool: 'Flag' } as Record<string, string>)[type.type] ?? fail(`união com ${type.type} em ${name}`);
    return `${doc([option.description?.trim() || `Forma \`${type.type}\`.`], '    ')}    ${variant}(${type.type}),\n`;
  });
  return `${head}${derive}#[serde(untagged)]\npub enum ${name} {\n${variants.join('')}}\n\n`;
}

function emitType(name: string): string {
  let schema = schemas[name]!;
  const request = requestTypes.has(name);
  if (schema.allOf) {
    // `allOf` de objetos: um objeto só, com os campos de todos.
    const merged: Json = { type: 'object', description: schema.description, properties: {}, required: [] };
    const merge = (part: Json) => {
      const target = part.$ref ? schemas[resolve(refName(part))]! : part;
      for (const inner of target.allOf ?? []) merge(inner);
      Object.assign(merged.properties, target.properties ?? {});
      merged.required.push(...(target.required ?? []));
    };
    merge(schema);
    schema = merged;
  }
  if (schema.oneOf) return emitUnion(name, schema, request);
  if (schema.type === 'string' && schema.enum) return emitEnum(name, schema);
  if (schema.type === 'object' && (schema.properties || isEmptyObject(schema))) return emitStruct(name, schema, request) + emitPage(name);
  return fail(`esquema de forma desconhecida: ${name} ${JSON.stringify(schema).slice(0, 200)}`);
}

function emitPage(name: string): string {
  if (!pages.has(name)) return '';
  const items = pages.get(name);
  const fields = fieldsOf(schemas[name]!, false);
  const token = fields.find((field) => field.json === 'next_page_token') ?? fail(`página sem cursor: ${name}`);
  const read = token.type === 'String' ? 'Some(&self.next_page_token)' : 'self.next_page_token.as_deref()';
  let out = `impl crate::Page for ${name} {\n    fn next_page_token(&self) -> Option<&str> {\n        ${read}\n    }\n}\n\n`;
  if (items) {
    const field = fields.find((candidate) => candidate.json === items)!;
    const item = /^Vec<(.+)>$/.exec(field.inner)![1];
    out += `impl crate::ItemPage for ${name} {\n    type Item = ${item};\n    fn into_items(self) -> Vec<${item}> {\n        self.${field.rust}${field.kind === 'required' ? '' : '.unwrap_or_default()'}\n    }\n}\n\n`;
  }
  return out;
}

// ---------------------------------------------------------------- recursos

interface Node {
  segments: string[];
  base: string;
  children: Map<string, Node>;
  operations: Operation[];
}

function tree(module: string): Node {
  const top: Node = { segments: [module], base: pascal(module), children: new Map(), operations: [] };
  for (const operation of operations.filter((item) => item.namespace[0] === module)) {
    let node = top;
    for (const segment of operation.namespace.slice(1)) {
      let child = node.children.get(segment);
      if (!child) {
        const segments = [...node.segments, segment];
        child = { segments, base: segments.slice(1).map(pascal).join(''), children: new Map(), operations: [] };
        node.children.set(segment, child);
      }
      node = child;
    }
    node.operations.push(operation);
  }
  // `social.ai.agents` e `social.aiAgents` dariam o mesmo nome: o mais raso ganha sufixo.
  const byBase = new Map<string, Node[]>();
  const visit = (node: Node) => {
    byBase.set(node.base, [...(byBase.get(node.base) ?? []), node]);
    node.children.forEach(visit);
  };
  visit(top);
  for (const nodes of byBase.values()) {
    nodes.sort((a, b) => (a === top ? -1 : b === top ? 1 : b.segments.length - a.segments.length));
    for (const node of nodes.slice(1)) node.base += 'Root';
  }
  return top;
}

/** Tipos do núcleo importados nos arquivos gerados: nenhuma chamada pode ter o mesmo nome. */
const OWN_NAMES = ['Call', 'Ferrazio', 'FilePart', 'RawResponse', 'Upload'];
const RESERVED = ['options', 'send', 'into_call', 'pages', 'all', 'clone', 'body'];
const SAMPLE: Record<string, [rust: string, text: string]> = {
  String: ['"s 1"', 's 1'],
  i32: ['7', '7'],
  i64: ['7', '7'],
  f64: ['1.5', '1.5'],
  bool: ['true', 'true'],
  NaiveDate: ['harness::date()', '2026-01-02'],
  'DateTime<Utc>': ['harness::instant()', '2026-01-02T03:04:05Z'],
  Decimal: ['harness::decimal()', '1.23'],
};

interface Emitted {
  method: string;
  builder: string;
  test: string;
}

function emitOperation(operation: Operation, node: Node, module: string): Emitted {
  const label = `${operation.method} ${operation.path}`;
  const used = new Set(['self', 'call']);
  const unique = (name: string) => {
    let out = name;
    while (used.has(out)) out = `${out.replace(/^r#/, '')}_`;
    used.add(out);
    return out;
  };
  const args: string[] = [];
  const steps: string[] = [];
  const values: string[] = [];
  const expectedQuery: string[] = [];
  const expectedHeaders: string[] = [];

  const enumFirst = (type: string) => schemas[type]?.enum?.[0] as string | undefined;
  /** Valor de teste de um parâmetro: em Rust e como texto. */
  const sample = (type: string): [string, string] => {
    const known = SAMPLE[type];
    if (known) return known;
    const first = enumFirst(type);
    if (first === undefined) return fail(`parâmetro ${type} em ${label}`);
    return [`ferrazio::${snake(module)}::${type}::from(${str(first)})`, first];
  };
  const paramType = (param: Param) => rustBase(split(param.schema).schema, '').type;

  const paramNames: string[] = [];
  let concrete = operation.path;
  for (const param of operation.pathParams) {
    const type = paramType(param);
    const name = unique(snake(param.name));
    args.push(`${name}: ${type === 'String' ? '&str' : type}`);
    paramNames.push(`&${name}`);
    const [value, text] = sample(type);
    values.push(value);
    concrete = concrete.replace(`{${param.name}}`, encodeURIComponent(text));
  }

  // Corpo
  const body = operation.body;
  let bodySetter = '';
  let bodyTest = '';
  if (body) {
    if (body.kind === 'multipart') {
      const meta = body.schema.properties.meta;
      const other = Object.keys(body.schema.properties).filter((key) => key !== 'meta' && key !== 'file');
      if (other.length) fail(`multipart com ${other} em ${label}`);
      if (meta) {
        const type = rust(meta).type;
        args.push(`${unique('meta')}: &${type}`);
        values.push(`&harness::sample("${type}")`);
      }
      args.push(`${unique('file')}: FilePart`);
      values.push('ferrazio::FilePart::new("a.txt", "abc")');
      steps.push(`call.set_multipart(${meta ? 'Some(meta)' : 'None::<&()>'}, file);`);
    } else if (body.kind === 'binary') {
      args.push(`${unique('content')}: impl Into<Upload>`);
      values.push('"abc"');
      steps.push('call.set_upload(content.into());');
    } else {
      const type = rustBase(body.schema, '');
      if (type.wire) fail(`corpo ${type.type} em ${label}`);
      const list = /^Vec<(.+)>$/.exec(type.type);
      const arg = type.type === 'String' ? '&str' : list ? `&[${list[1]}]` : `&${type.type}`;
      const value = type.type === 'String' ? '"texto"' : list ? `&[harness::sample("${list[1]}")]` : type.type === 'Map<String, Value>' ? '&serde_json::Map::new()' : `&harness::sample("${type.type}")`;
      const set = body.kind === 'form' ? 'set_form' : 'set_json';
      if (body.required) {
        args.push(`${unique('body')}: ${arg}`);
        values.push(value);
        steps.push(`call.${set}(body);`);
      } else {
        bodySetter = `    /// Corpo da requisição (opcional).\n    #[inline]\n    pub fn body(mut self, body: ${arg}) -> Self {\n        self.0.${set}(body);\n        self\n    }\n\n`;
        bodyTest = `.body(${value})`;
      }
    }
  }

  // Query e cabeçalhos
  let setters = '';
  let chain = '';
  const setterNames = new Set(RESERVED);
  const place = (param: Param, where: 'query' | 'header') => {
    const type = where === 'header' ? 'String' : paramType(param);
    const list = /^Vec<(.+)>$/.exec(type);
    const element = list ? list[1]! : type;
    const [value, text] = sample(element);
    if (where === 'header') expectedHeaders.push(param.name.toLowerCase());
    else expectedQuery.push(`${param.name}=${text}`);
    const set = (target: string, name: string) =>
      where === 'header'
        ? `${target}.set_header(${str(param.name.toLowerCase())}, ${name});`
        : list
          ? `${target}.set_query_list(${str(param.name)}, ${name}${element === 'String' ? '.into_iter().map(Into::<String>::into)' : ''});`
          : element === 'String'
            ? `${target}.set_query(${str(param.name)}, &${name});`
            : `${target}.set_query(${str(param.name)}, &${name});`;
    const argType = list ? `impl IntoIterator<Item = ${element === 'String' ? 'impl Into<String>' : element}>` : type === 'String' ? '&str' : type;
    const testValue = list ? `[${value}]` : value;
    if (param.required) {
      const name = unique(snake(param.name));
      args.push(`${name}: ${argType}`);
      values.push(testValue);
      steps.push(set('call', name));
      return;
    }
    let name = snake(param.name);
    if (setterNames.has(name)) name = `${snakeRaw(param.name)}_${where}`;
    if (setterNames.has(name)) fail(`parâmetro repetido ${name} em ${label}`);
    setterNames.add(name);
    setters += `${doc([param.description?.trim() || `Parâmetro \`${param.name}\`.`], '    ')}    #[inline]\n    pub fn ${name}(mut self, ${name}: ${argType}) -> Self {\n        ${set('self.0', name)}\n        self\n    }\n\n`;
    chain += `.${name}(${testValue})`;
  };
  for (const param of operation.query.filter((item) => item.required)) place(param, 'query');
  for (const param of operation.headers.filter((item) => item.required)) place(param, 'header');
  const cursor = operation.paginated;
  for (const param of operation.query.filter((item) => !item.required)) place(param, 'query');
  for (const param of operation.headers.filter((item) => !item.required)) place(param, 'header');

  // Resposta
  const { kind, schema } = operation.reply;
  let output = { json: '', json_or_empty: '', text: 'String', raw: 'RawResponse', empty: '()' }[kind];
  if (schema) {
    const type = rust(schema);
    if (type.wire) fail(`resposta ${type.type} em ${label}`);
    output = kind === 'json_or_empty' ? `Option<${type.type}>` : type.type;
  }

  const wrapped = setters !== '' || bodySetter !== '' || cursor;
  const plainName = (node.segments.length === 1 ? '' : node.base) + pascal(operation.name);
  // Já existe um tipo com este nome no módulo.
  const builderName = OWN_NAMES.includes(plainName) || usedBy.get(plainName)?.has(module) ? `${plainName}Call` : plainName;
  const params = `&[${paramNames.join(', ')}]`;
  const open = (operation.raw.security ?? []).length === 0;
  const create = `Call::${kind}(&self.0, Method::${operation.method}, ${str(operation.path)}, ${params})${open ? '.public()' : ''}`;
  const finish = wrapped ? `ops::${builderName}(${steps.length ? 'call' : create})` : steps.length ? 'call' : create;
  const lines = steps.length ? [`let mut call = ${create};`, ...steps, finish] : [finish];
  const deprecated = operation.raw.deprecated
    ? `    #[deprecated(note = ${str(String(operation.raw['x-ferrazio-motivo-depreciacao'] ?? 'rota descontinuada').replace(/\s+/g, ' '))})]\n`
    : '';
  const argDocs = operation.pathParams
    .map((param, index) => (param.description ? `- \`${paramNames[index]!.slice(1).replace(/^r#/, '')}\`: ${param.description.replace(/\s*\n\s*/g, ' ')}` : ''))
    .filter(Boolean)
    .join('\n');
  const method =
    doc([operation.raw.summary, operation.raw.description, argDocs, `Rota: \`${label}\`${open ? ' (pública)' : ''}`], '    ') +
    deprecated +
    (args.length > 7 ? '    #[allow(clippy::too_many_arguments)]\n' : '') +
    `    #[inline]\n    pub fn ${snake(operation.name)}(&self${args.map((arg) => `, ${arg}`).join('')}) -> ${wrapped ? `ops::${builderName}` : `Call<${output}>`} {\n        ${lines.join('\n        ')}\n    }\n\n`;

  let builder = '';
  if (wrapped) {
    const access = [module, ...node.segments.slice(1)].map((segment) => `${snake(segment)}()`).join('.');
    builder = `operation! {\n    /// Chamada de \`${access}.${snakeRaw(operation.name)}\`.\n    ${builderName} -> ${output}\n}\n`;
    if (setters || bodySetter) builder += `impl ${builderName} {\n${bodySetter}${setters}}\n`;
    if (cursor) builder += `paginated!(${builderName}, ${output}${pages.get(output) ? ', items' : ''});\n`;
    builder += '\n';
  }

  const path = [module, ...node.segments.slice(1)].map((segment) => `.${snake(segment)}()`).join('');
  const list = (items: string[]) => `&[${items.map(str).join(', ')}]`;
  const test = `    t.call(${str(operation.method)}, ${str(operation.path)}, ${str(concrete)}, ${list(expectedQuery)}, ${list(expectedHeaders)}, |fz| Box::pin(async move { fz${path}.${snake(operation.name)}(${values.join(', ')})${chain}${bodyTest}.send().await.map(drop) })).await;\n`;
  return { method, builder, test };
}

// ---------------------------------------------------------------- montagem

const HEADER = '// Gerado por scripts/generate.ts. Não edite.\n\n';
const files = new Map<string, string>();

function typeImports(text: string): string {
  const has = (name: string) => new RegExp(`\\b${name}\\b(?! = ")`).test(text.replace(/^\s*\/\/\/.*$/gm, ''));
  let out = '';
  if (has('BTreeMap')) out += 'use std::collections::BTreeMap;\n';
  const chrono = ['DateTime', 'NaiveDate', 'Utc'].filter(has);
  if (chrono.length) out += `use chrono::{${chrono.join(', ')}};\n`;
  if (has('Decimal')) out += 'use rust_decimal::Decimal;\n';
  const serde = ['Deserialize', 'Serialize'].filter(has);
  if (serde.length) out += `use serde::{${serde.join(', ')}};\n`;
  const json = ['Map', 'Value'].filter(has);
  if (json.length) out += `use serde_json::{${json.join(', ')}};\n`;
  const own = ['Nullable', 'Secret', 'string_enum', 'tagged_union'].filter(has);
  if (own.length) out += `use crate::types::{${own.join(', ')}};\n`;
  return out;
}

const names = [...usedBy.keys()].sort();
const isShared = (name: string) => usedBy.get(name)!.size > 1;
const shared = names.filter(isShared).map(emitType).join('');
files.set('src/generated/shared.rs', `//! Tipos usados por mais de um módulo.\n${HEADER}${typeImports(shared)}\n${shared}`);

let index = `//! Módulos da API, um por feature.\n${HEADER}#![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items, clippy::doc_markdown)]\n#![allow(clippy::new_without_default, clippy::should_implement_trait, clippy::wrong_self_convention, clippy::module_inception)]\n#![allow(rustdoc::bare_urls, rustdoc::broken_intra_doc_links, rustdoc::invalid_html_tags, rustdoc::redundant_explicit_links)]\n\n`;
index += `#[cfg(any(${modules.map((module) => `feature = "${feature(module)}"`).join(', ')}))]\nmod shared;\n\n`;
let contract = '';
const counts: string[] = [];

function feature(module: string): string {
  return snakeRaw(module).replace(/_/g, '-');
}

for (const module of modules) {
  const own = names.filter((name) => !isShared(name) && usedBy.get(name)!.has(module));
  const borrowed = names.filter((name) => isShared(name) && usedBy.get(name)!.has(module));
  const types = own.map(emitType).join('');
  const inTypes = borrowed.filter((name) => own.some((item) => [...refs(schemas[item])].includes(name)));
  const dir = `src/generated/${snakeRaw(module)}`;
  files.set(
    `${dir}/types.rs`,
    `//! Tipos do módulo \`${module}\`.\n${HEADER}${typeImports(types)}${inTypes.length ? `use crate::generated::shared::{${inTypes.join(', ')}};\n` : ''}\n${types}`,
  );

  let resources = '';
  let builders = '';
  const tests: string[] = [];
  const seen = new Set<string>();
  const visit = (node: Node) => {
    const access = ['fz', ...node.segments.map((segment) => `${snake(segment)}()`)].join('.');
    resources += `/// Rotas de \`${node.segments.map(snakeRaw).join('.')}\`. Acesso: \`${access}\`.\n#[derive(Debug, Clone)]\npub struct ${node.base}(pub(crate) Ferrazio);\n\nimpl ${node.base} {\n`;
    const methods = new Set<string>();
    for (const [segment, child] of node.children) {
      methods.add(snake(segment));
      resources += `    /// Rotas de \`${child.segments.map(snakeRaw).join('.')}\`.\n    pub fn ${snake(segment)}(&self) -> ${child.base} {\n        ${child.base}(self.0.clone())\n    }\n\n`;
    }
    for (const operation of node.operations) {
      if (methods.has(snake(operation.name))) fail(`método repetido: ${access}.${snake(operation.name)}`);
      methods.add(snake(operation.name));
      const emitted = emitOperation(operation, node, module);
      resources += emitted.method;
      const builder = /^ {4}(\w+) -> /m.exec(emitted.builder)?.[1];
      if (builder) {
        if (seen.has(builder)) fail(`construtor repetido: ${module}::ops::${builder}`);
        seen.add(builder);
      }
      builders += emitted.builder;
      tests.push(emitted.test);
    }
    resources += '}\n\n';
    node.children.forEach(visit);
  };
  const top = tree(module);
  visit(top);

  const uses = (text: string, names: string[]) => names.filter((name) => new RegExp(`\\b${name}\\b`).test(text.replace(/^\s*\/\/\/.*$/gm, '')));
  const known = [...own, ...borrowed];
  const imports = (text: string) => {
    let out = '';
    const chrono = uses(text, ['DateTime', 'NaiveDate', 'Utc']);
    if (chrono.length) out += `use chrono::{${chrono.join(', ')}};\n`;
    if (uses(text, ['Method']).length) out += 'use reqwest::Method;\n';
    if (uses(text, ['Decimal']).length) out += 'use rust_decimal::Decimal;\n';
    const json = uses(text, ['Map', 'Value']);
    if (json.length) out += `use serde_json::{${json.join(', ')}};\n`;
    const crate = uses(text, OWN_NAMES);
    if (crate.length) out += `use crate::{${crate.join(', ')}};\n`;
    const macros = uses(text, ['operation', 'paginated']);
    if (macros.length) out += `use crate::call::{${macros.join(', ')}};\n`;
    const types = [...new Set(text.replace(/^\s*\/\/\/.*$/gm, '').match(/\b[A-Z]\w+\b(?!\s*\()/g) ?? [])].filter((name) => known.includes(name));
    return { out, types };
  };
  const resourceNames = new Set([...resources.matchAll(/^pub struct (\w+)/gm)].map((match) => match[1]!));
  const typed = (text: string, clash: Set<string>, level: string) => {
    const { out, types } = imports(text);
    for (const name of types) if (clash.has(name)) fail(`tipo e recurso com o mesmo nome em ${module}: ${name}`);
    return `${out}${/\bops::/.test(text) ? `use ${level}::ops;\n` : ''}${types.length ? `use ${level}::{${types.sort().join(', ')}};\n` : ''}`;
  };
  files.set(`${dir}/resources.rs`, `//! Rotas do módulo \`${module}\`.\n${HEADER}${typed(resources, resourceNames, 'super')}\n${resources}`);
  if (builders) files.set(`${dir}/ops.rs`, `//! Chamadas com parâmetros opcionais do módulo \`${module}\`.\n${HEADER}${typed(builders, seen, 'super')}\n${builders}`);
  files.set(
    `${dir}/mod.rs`,
    `//! Módulo \`${module}\`: tipos aqui, rotas em [\`resources\`].\n${HEADER}${builders ? 'pub mod ops;\n' : ''}pub mod resources;\nmod types;\n\n${own.length ? 'pub use types::*;\n' : ''}${borrowed.length ? `pub use super::shared::{${borrowed.join(', ')}};\n` : ''}`,
  );
  const cfg = `#[cfg(feature = "${feature(module)}")]\n`;
  index += `${cfg}pub mod ${snake(module)};\n`;

  const chunks: string[] = [];
  for (let start = 0; start < tests.length; start += 40) chunks.push(tests.slice(start, start + 40).join(''));
  const testTypes = known.map((name) => `    t.shape::<ferrazio::${snake(module)}::${name}>(${str(name)});\n`).join('');
  files.set(
    `tests/contract/${snakeRaw(module)}.rs`,
    `${HEADER}use crate::harness::${/\bharness::/.test(tests.join('')) ? '{self, Contract}' : 'Contract'};\n\n#[test]\nfn types() {\n    let mut t = Contract::shapes();\n${testTypes}    t.finish();\n}\n\n` +
      chunks.map((chunk, part) => `#[tokio::test]\nasync fn calls_${part}() {\n    let mut t = Contract::calls().await;\n${chunk}    t.finish();\n}\n`).join('\n'),
  );
  contract += `${cfg}#[path = "contract/${snakeRaw(module)}.rs"]\nmod ${snake(module)};\n`;
  counts.push(`${module}: ${tests.length} operações, ${own.length} tipos`);
}

index += '\nimpl crate::Ferrazio {\n';
for (const module of modules) {
  index += `    /// Módulo \`${module}\`.\n    #[cfg(feature = "${feature(module)}")]\n    pub fn ${snake(module)}(&self) -> ${snake(module)}::resources::${pascal(module)} {\n        ${snake(module)}::resources::${pascal(module)}(self.clone())\n    }\n\n`;
}
index += '}\n';
files.set('src/generated/mod.rs', index);
files.set('tests/contract.rs', `//! Cada tipo e cada operação da especificação, contra um servidor local.\n${HEADER}#![allow(deprecated)]\n\n#[allow(dead_code)]\nmod harness;\n\n${contract}`);

const manifest = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const marker = /# <modulos>[\s\S]*# <\/modulos>/;
if (!marker.test(manifest)) fail('Cargo.toml sem a marca <modulos>');
files.set(
  'Cargo.toml',
  manifest.replace(marker, `# <modulos> gerado por scripts/generate.ts\nfull = [\n${['webhooks', ...modules.map(feature)].map((name) => `    "${name}",\n`).join('')}]\n${modules.map((module) => `${feature(module)} = []\n`).join('')}# </modulos>`),
);

const total = operations.length;
rmSync(join(root, 'src/generated'), { recursive: true, force: true });
rmSync(join(root, 'tests/contract'), { recursive: true, force: true });
for (const [name, text] of files) {
  mkdirSync(dirname(join(root, name)), { recursive: true });
  writeFileSync(join(root, name), text);
}
console.log(`${counts.join('\n')}\ntotal: ${total} operações, ${names.length} tipos (${names.filter(isShared).length} compartilhados)`);
