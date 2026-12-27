# SvelteKit (adapter-node) image: dashboard, editor, public renderer and the BFF.
FROM node:24-bookworm-slim AS build
WORKDIR /app
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
# SvelteKit validates declared env vars while building. None are `static`, so real values
# are read when the server starts; these placeholders never reach the output.
ENV API_INTERNAL_URL=http://build-placeholder.invalid \
    PUBLIC_APP_ORIGIN=http://build-placeholder.invalid \
    PUBLIC_SANDBOX_ORIGIN=http://build-placeholder.invalid \
    PUBLIC_ASSET_ORIGIN=http://build-placeholder.invalid
RUN npm run build && npm prune --omit=dev

FROM node:24-bookworm-slim
WORKDIR /app
ENV NODE_ENV=production PORT=3000
COPY --from=build --chown=node /app/build ./build
COPY --from=build --chown=node /app/node_modules ./node_modules
COPY --from=build --chown=node /app/package.json ./
USER node
EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s \
  CMD ["node", "-e", "fetch('http://127.0.0.1:3000/').then(r => process.exit(r.status < 500 ? 0 : 1)).catch(() => process.exit(1))"]
CMD ["node", "build"]
