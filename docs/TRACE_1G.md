| Requirement | Implementation | Verification |
|---|---|---|
| Definition + DAG | arum-workflow / install_workflow | engine.rs |
| Guard + CAS | persistence workflow.rs and declarative.rs | workflow_lab.rs |
| Segregation | allowed/different_from/event history | engine.rs / workflow_lab |
| Task SLA | workflow_instance, flow_now | engine / workflow.spec.ts |
| Events | 0006 workflow_event | workflow_lab pending |
| Client | Workflow.tsx | Playwright |
