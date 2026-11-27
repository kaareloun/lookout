# Builds the pre-rendered site and serves the static files. Dokkr builds it with site/ as the root.
FROM node:22-bookworm-slim AS build
WORKDIR /app
RUN corepack enable
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY . .
RUN pnpm build

FROM joseluisq/static-web-server:2
COPY --from=build /app/dist/client /public
ENV SERVER_PORT=3000 \
    SERVER_ROOT=/public \
    SERVER_COMPRESSION=true \
    SERVER_CACHE_CONTROL_HEADERS=true
EXPOSE 3000
