//! Caminhada pelas listas paginadas por cursor.

use std::collections::HashSet;
use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use futures_core::Stream;
use serde::de::DeserializeOwned;

use crate::call::Call;
use crate::client::BoxFuture;
use crate::error::Result;

/// Resposta que traz o cursor da página seguinte.
pub trait Page {
    /// Cursor da próxima página; `None` ou vazio na última.
    fn next_page_token(&self) -> Option<&str>;
}

/// Página com uma lista de itens.
pub trait ItemPage: Page {
    /// Item da lista.
    type Item;
    /// Os itens desta página.
    fn into_items(self) -> Vec<Self::Item>;
}

/// Páginas de uma lista, uma por vez. É um [`Stream`]; sem ele, use
/// [`next`](Self::next).
#[must_use = "nada é buscado antes do primeiro .next().await"]
pub struct Pages<P> {
    /// `None` depois da última página ou de um erro.
    call: Option<Call<P>>,
    token: Option<String>,
    /// Cursores já pedidos: um que volta (A, B, A) encerra a caminhada.
    seen: HashSet<String>,
    pending: Option<BoxFuture<'static, Result<P>>>,
}

impl<P> fmt::Debug for Pages<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pages({:?})", self.call)
    }
}

impl<P> Unpin for Pages<P> {}

impl<P: Page + DeserializeOwned + Send + 'static> Pages<P> {
    pub(crate) fn new(call: Call<P>) -> Self {
        Pages {
            call: Some(call),
            token: None,
            seen: HashSet::new(),
            pending: None,
        }
    }

    /// Próxima página; `None` quando acabou.
    pub async fn next(&mut self) -> Option<Result<P>> {
        std::future::poll_fn(|cx| Pin::new(&mut *self).poll_next(cx)).await
    }

    /// Percorre os itens em vez das páginas.
    pub fn items(self) -> Items<P>
    where
        P: ItemPage,
    {
        Items {
            pages: self,
            buffer: Vec::new().into_iter(),
        }
    }
}

impl<P: Page + DeserializeOwned + Send + 'static> Stream for Pages<P> {
    type Item = Result<P>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = &mut *self;
        if this.pending.is_none() {
            let Some(call) = &this.call else {
                return Poll::Ready(None);
            };
            let mut call = call.clone();
            if let Some(token) = &this.token {
                call.set_query("page_token", token);
            }
            this.pending = Some(Box::pin(call.send()));
        }
        let Some(pending) = &mut this.pending else {
            return Poll::Ready(None);
        };
        let page = ready!(pending.as_mut().poll(cx));
        this.pending = None;
        let next = page
            .as_ref()
            .ok()
            .and_then(Page::next_page_token)
            .filter(|token| !token.is_empty())
            .map(str::to_owned);
        match next {
            Some(token) if this.seen.insert(token.clone()) => this.token = Some(token),
            _ => this.call = None,
        }
        Poll::Ready(Some(page))
    }
}

/// Itens de uma lista, com as páginas buscadas sob demanda. É um [`Stream`];
/// sem ele, use [`next`](Self::next).
#[must_use = "nada é buscado antes do primeiro .next().await"]
pub struct Items<P: ItemPage> {
    pages: Pages<P>,
    buffer: std::vec::IntoIter<P::Item>,
}

impl<P: ItemPage> fmt::Debug for Items<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Items({:?})", self.pages.call)
    }
}

impl<P: ItemPage> Unpin for Items<P> {}

impl<P: ItemPage + DeserializeOwned + Send + 'static> Items<P> {
    /// Próximo item; `None` quando acabou.
    pub async fn next(&mut self) -> Option<Result<P::Item>> {
        std::future::poll_fn(|cx| Pin::new(&mut *self).poll_next(cx)).await
    }

    /// Junta até `limit` itens numa lista, sem buscar página além do necessário.
    pub async fn take(mut self, limit: usize) -> Result<Vec<P::Item>> {
        let mut out = Vec::new();
        while out.len() < limit {
            match self.next().await {
                Some(item) => out.push(item?),
                None => break,
            }
        }
        Ok(out)
    }

    /// Junta todos os itens numa lista. Em lista grande, prefira [`take`](Self::take).
    pub async fn to_vec(self) -> Result<Vec<P::Item>> {
        self.take(usize::MAX).await
    }
}

impl<P: ItemPage + DeserializeOwned + Send + 'static> Stream for Items<P> {
    type Item = Result<P::Item>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            if let Some(item) = self.buffer.next() {
                return Poll::Ready(Some(Ok(item)));
            }
            match ready!(Pin::new(&mut self.pages).poll_next(cx)) {
                Some(Ok(page)) => self.buffer = page.into_items().into_iter(),
                Some(Err(error)) => return Poll::Ready(Some(Err(error))),
                None => return Poll::Ready(None),
            }
        }
    }
}
