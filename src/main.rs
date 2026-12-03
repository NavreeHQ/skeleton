//! The Skeleton binary. With no arguments (or `serve`) it starts the HTTP
//! server; every other command runs against the same app: `migrate`,
//! `db:seed`, `queue:work`, `routes`, `list`, ... (`navree <command>`
//! forwards to it, and `navree list` shows them all).

use navree::config::ConfigSources;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<(), navree::kernel::BoxError> {
    // The files under `config/`, then `.env`, then `APP_*` environment variables.
    skeleton::app(ConfigSources::defaults()).run()
}
