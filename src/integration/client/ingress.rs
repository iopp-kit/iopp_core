//! Route dispatch for [`Incoming`] and [`Admit`] operations (HTTP/Django adapters).

use super::operation::traits::{Admit, Incoming};

/// Find push-in ingest operation by [`Incoming::route`].
pub fn resolve_incoming<'a, I: Incoming>(
    route: &str,
    table: &'a [(&'static str, I)],
) -> Option<&'a I> {
    table
        .iter()
        .find(|(pattern, op)| *pattern == route || op.route() == route)
        .map(|(_, op)| op)
}

/// Find admit operation by [`Admit::route`].
pub fn resolve_admit<'a, A: Admit>(route: &str, table: &'a [(&'static str, A)]) -> Option<&'a A> {
    table
        .iter()
        .find(|(pattern, op)| *pattern == route || op.route() == route)
        .map(|(_, op)| op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integration::client::ClientError;

    struct RouteIncoming(&'static str);

    impl Incoming for RouteIncoming {
        fn route(&self) -> &'static str {
            self.0
        }

        fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
            Ok("id".into())
        }

        fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
            Ok(body.to_vec())
        }
    }

    #[test]
    fn resolve_incoming_by_hook_route() {
        let table = [("ignored", RouteIncoming("/hooks/x"))];
        assert!(resolve_incoming("/hooks/x", &table).is_some());
        assert!(resolve_incoming("/other", &table).is_none());
    }
}