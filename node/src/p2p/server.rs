
async fn inbound_listener(accept_nodes: bool, port: u16) -> std::io::Result<Option<TcpListener>> {
    if !accept_nodes {
        return Ok(None);
    }
    TcpListener::bind(("0.0.0.0", port)).await.map(Some)
}

impl P2PManage {
    pub(crate) async fn server(&self) -> std::io::Result<Option<TcpListener>> {
        inbound_listener(self.cnf.accept_nodes, self.cnf.listen).await
    }
}

#[cfg(test)]
mod outbound_only_tests {
    use super::*;

    #[tokio::test]
    async fn disabled_inbound_does_not_bind_or_require_a_free_port() {
        let occupied = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = occupied.local_addr().unwrap().port();
        assert!(inbound_listener(false, port).await.unwrap().is_none());
        assert!(inbound_listener(false, 0).await.unwrap().is_none());
    }
}
