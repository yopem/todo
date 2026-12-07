FROM docker.io/library/node:24-bookworm-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build:ssr \
    && test -s public/build/manifest.json \
    && test -s bootstrap/ssr/app.js \
    && npm prune --omit=dev

FROM docker.io/library/rust:1.100.1-bookworm AS rust-build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database

FROM rust-build AS rust-local
RUN cargo build --locked --bin todo

FROM rust-build AS rust-production
RUN cargo build --locked --release --bin todo

FROM docker.io/library/node:24-bookworm-slim AS runtime
WORKDIR /app
COPY --from=frontend /app/package.json ./
COPY --from=frontend /app/node_modules ./node_modules
COPY --from=frontend /app/public ./public
COPY --from=frontend /app/bootstrap/ssr ./bootstrap/ssr
COPY resources/views ./resources/views
COPY docker-entrypoint.sh /usr/local/bin/todo-entrypoint
RUN chmod 755 /usr/local/bin/todo-entrypoint \
    && mkdir -p storage/app storage/logs \
    && chown -R node:node storage
USER node
EXPOSE 8000
ENTRYPOINT ["todo-entrypoint"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8000"]

FROM runtime AS local
COPY --from=rust-local /app/target/debug/todo /usr/local/bin/todo

FROM runtime AS production
COPY --from=rust-production /app/target/release/todo /usr/local/bin/todo
