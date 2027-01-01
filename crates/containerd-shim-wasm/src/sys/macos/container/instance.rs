use std::marker::PhantomData;

use chrono::{DateTime, Utc};
use containerd_shimkit::sandbox::{
    Error as SandboxError, Instance as SandboxInstance, InstanceConfig,
};

use crate::shim::Shim;

pub struct Instance<S: Shim>(PhantomData<S>);

impl<S: Shim> SandboxInstance for Instance<S> {
    async fn new(_id: String, _cfg: &InstanceConfig) -> Result<Self, SandboxError> {
        todo!()
    }

    async fn start(&self) -> Result<u32, SandboxError> {
        todo!()
    }

    async fn kill(&self, _signal: u32) -> Result<(), SandboxError> {
        todo!()
    }

    async fn delete(&self) -> Result<(), SandboxError> {
        todo!()
    }

    async fn wait(&self) -> (u32, DateTime<Utc>) {
        todo!()
    }
}
