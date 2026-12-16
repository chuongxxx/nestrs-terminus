use nest_core::{
    Injectable, Module, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken, interfaces::NativeModule,
};
use std::sync::Arc;
use terminus::{
    HealthCheckService, HealthCheckServiceError, HealthCheckStatus, HealthIndicatorService,
    TerminusModule,
};

struct HealthConsumer {
    service: Arc<HealthCheckService>,
    indicator: Arc<HealthIndicatorService>,
}

#[Injectable]
impl HealthConsumer {
    fn new(service: Arc<HealthCheckService>, indicator: Arc<HealthIndicatorService>) -> Self {
        Self { service, indicator }
    }
}

#[Module(imports = [TerminusModule], providers = [HealthConsumer])]
#[derive(Default)]
struct HealthFeature;

#[tokio::test]
async fn imports_terminus_by_type_and_injects_health_providers() {
    let app = NestFactory::createApplicationContext(
        &HealthFeature::definition(),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let consumer = app
        .get(&InjectionToken::of::<HealthConsumer>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<HealthConsumer>()
        .unwrap();
    let indicator = consumer.indicator.clone();
    let result = consumer
        .service
        .check(vec![Box::new(move || {
            let indicator = indicator.clone();
            Box::pin(async move { Ok(indicator.check("example").up(())) })
        })])
        .await
        .unwrap();
    assert_eq!(result.status, HealthCheckStatus::Ok);
    assert_eq!(result.details["example"]["status"], "up");
    app.close(None).await.unwrap();
    assert!(matches!(
        consumer.service.check(vec![]).await,
        Err(HealthCheckServiceError::ServiceUnavailable(result))
            if result.status == HealthCheckStatus::ShuttingDown
    ));
}
