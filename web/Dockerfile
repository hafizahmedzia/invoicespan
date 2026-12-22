# Tools only: the source and node_modules are mounted by compose.yaml.
FROM node:26.15.1-bookworm-slim@sha256:91800df00693b328158b9ed5ed77eb28d63afdba500fed37789eed57dc17e214
ENV ASTRO_TELEMETRY_DISABLED=1 PLAYWRIGHT_BROWSERS_PATH=/ms-playwright
# Keep in step with @playwright/test in package.json (tests/unit.test.ts checks this).
RUN npx --yes playwright@1.66.0 install --with-deps --only-shell chromium \
  && rm -rf /root/.npm /var/lib/apt/lists/*
WORKDIR /repo/web
