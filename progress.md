Original prompt: [$develop-web-game](C:\Users\zhoudongsheng\.codex\skills\develop-web-game\SKILL.md) cargo run -p jkconfig-web -- -s jkconfig-web\tests\test-schema.json  测试开启服务器，playwright 测试页面，并修复问题 ， npm 构建应该在 build.rs 完成，而不是页面提示

2026-03-11
- Initialized progress tracking.
- Plan: run `cargo run -p jkconfig-web -- -s jkconfig-web\tests\test-schema.json`, test page via Playwright, identify issue, and fix so npm build is handled in `build.rs` instead of runtime page hint.
