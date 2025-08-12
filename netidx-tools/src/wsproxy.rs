use anyhow::{Context, Result};
use netidx::resolver_client::DesiredAuth;

use crate::publisher;

pub(super) async fn run(
    cfg: netidx::config::Config,
    auth: DesiredAuth,
    pcfg: publisher::Params,
    proxy: netidx_wsproxy::config::Config,
) -> Result<()> {
    env_logger::init();
    let publisher::Params { bind, timeout } = pcfg;
    netidx_wsproxy::run(cfg, auth, bind, timeout, proxy).await.context("ws proxy")
}
