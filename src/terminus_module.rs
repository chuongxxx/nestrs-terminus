use crate::terminus_options_interface::{TerminusAsyncOptions, TerminusModuleOptions};
use crate::terminus_providers::{
    Provider, createAsyncOptionsProvider, createOptionsProvider, createTerminusProviders,
};

#[derive(Clone, Debug)]
pub struct DynamicModule {
    pub module: &'static str,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<&'static str>,
}

#[derive(Default)]
pub struct TerminusModule;

impl nest_core::interfaces::NativeModule for TerminusModule {
    fn definition() -> nest_core::interfaces::ModuleDefinition {
        use crate::graceful_shutdown_timeout::GracefulShutdownService;
        use crate::health_check::{ConsoleLogger, HealthCheckExecutor, HealthCheckService};
        use crate::health_indicator::{
            DiskHealthIndicator, GRPCHealthIndicator, HealthIndicatorService, HttpHealthIndicator,
            MemoryHealthIndicator, MicroserviceHealthIndicator, MikroOrmHealthIndicator,
            MongooseHealthIndicator, PrismaHealthIndicator, SequelizeHealthIndicator,
            SysinfoDiskSpace, TypeOrmHealthIndicator,
        };
        use nest_core::{
            hooks::NativeLifecycle,
            injector::instance_wrapper::InjectionToken,
            interfaces::{ModuleDefinition, ModuleMetadata, NativeProvider},
        };
        use std::sync::Arc;

        let mut metadata = ModuleMetadata::new::<Self>("TerminusModule");
        let options = TerminusModuleOptions::default();
        let check = HealthCheckService::new(
            HealthCheckExecutor::new(),
            crate::terminus_providers::create_error_logger(&options),
            Box::new(ConsoleLogger),
        );
        metadata.providers.push(NativeProvider::value(
            InjectionToken::of::<TerminusModuleOptions>(),
            "TerminusModuleOptions",
            Arc::new(options.clone()),
        ));
        metadata.providers.push(
            NativeProvider::value(
                InjectionToken::of::<GracefulShutdownService>(),
                "GracefulShutdownService",
                Arc::new(GracefulShutdownService::new(options)),
            )
            .with_lifecycle(NativeLifecycle {
                beforeApplicationShutdown: Some(Arc::new(|instance, signal| {
                    Box::pin(async move {
                        let service = instance
                            .downcast::<GracefulShutdownService>()
                            .map_err(|_| "wrong graceful shutdown provider type")?;
                        service.beforeApplicationShutdown(signal.as_deref()).await;
                        Ok(())
                    })
                })),
                ..Default::default()
            }),
        );

        macro_rules! exported {
            ($type:ty, $value:expr) => {{
                let token = InjectionToken::of::<$type>();
                metadata.providers.push(NativeProvider::value(
                    token.clone(),
                    stringify!($type),
                    Arc::new($value),
                ));
                metadata.exports.push(token);
            }};
        }

        exported!(HealthIndicatorService, HealthIndicatorService::new());
        let health_check_token = InjectionToken::of::<HealthCheckService>();
        metadata.providers.push(
            NativeProvider::value(
                health_check_token.clone(),
                "HealthCheckService",
                Arc::new(check),
            )
            .with_lifecycle(NativeLifecycle {
                beforeApplicationShutdown: Some(Arc::new(|instance, _| {
                    Box::pin(async move {
                        let service = instance
                            .downcast::<HealthCheckService>()
                            .map_err(|_| "wrong health service provider type")?;
                        service.healthCheckExecutor.beforeApplicationShutdown();
                        Ok(())
                    })
                })),
                ..Default::default()
            }),
        );
        metadata.exports.push(health_check_token);
        exported!(HttpHealthIndicator, HttpHealthIndicator::new());
        exported!(TypeOrmHealthIndicator, TypeOrmHealthIndicator::new());
        exported!(MongooseHealthIndicator, MongooseHealthIndicator::new());
        exported!(MikroOrmHealthIndicator, MikroOrmHealthIndicator::new());
        exported!(SequelizeHealthIndicator, SequelizeHealthIndicator::new());
        exported!(PrismaHealthIndicator, PrismaHealthIndicator::new());
        exported!(
            MicroserviceHealthIndicator,
            MicroserviceHealthIndicator::new()
        );
        exported!(GRPCHealthIndicator, GRPCHealthIndicator::new());
        exported!(
            DiskHealthIndicator,
            DiskHealthIndicator::new(Box::new(SysinfoDiskSpace))
        );
        exported!(MemoryHealthIndicator, MemoryHealthIndicator::new());

        ModuleDefinition::static_module(metadata)
    }
}

impl TerminusModule {
    pub fn forRoot(options: TerminusModuleOptions) -> DynamicModule {
        let mut providers = baseProviders();
        providers.push(createOptionsProvider(options.clone()));
        providers.extend(createTerminusProviders(Some(options)));

        DynamicModule {
            module: "TerminusModule",
            imports: vec![],
            providers,
            exports: exports_(),
        }
    }

    pub fn forRootAsync(options: TerminusAsyncOptions) -> DynamicModule {
        let mut providers = baseProviders();
        providers.extend(Self::createAsyncProviders(&options));
        providers.extend(createTerminusProviders(None));

        DynamicModule {
            module: "TerminusModule",
            imports: options.imports,
            providers,
            exports: exports_(),
        }
    }

    fn createAsyncProviders(_options: &TerminusAsyncOptions) -> Vec<Provider> {
        vec![createAsyncOptionsProvider()]
    }
}

pub fn baseProviders() -> Vec<Provider> {
    vec![]
}

pub fn exports_() -> Vec<&'static str> {
    vec![
        "HealthIndicatorService",
        "HealthCheckService",
        "HttpHealthIndicator",
        "TypeOrmHealthIndicator",
        "MongooseHealthIndicator",
        "MikroOrmHealthIndicator",
        "SequelizeHealthIndicator",
        "PrismaHealthIndicator",
        "MicroserviceHealthIndicator",
        "GRPCHealthIndicator",
        "DiskHealthIndicator",
        "MemoryHealthIndicator",
    ]
}
