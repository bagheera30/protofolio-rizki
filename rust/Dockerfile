# Build dari root projek: docker build -f rust/Dockerfile .
FROM oven/bun:1-alpine AS web
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY . .
# VITE_* ditanam saat build dan terlihat publik. EMAIL_* hanya diberikan saat container jalan.
ARG VITE_URL_PROFILE
ARG VITE_URL_DOWNLOAD_CV
RUN bun run build

FROM rust:1-alpine AS server
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY rust/ ./
RUN cargo build --release --locked

FROM scratch
WORKDIR /app
COPY --from=server /app/target/release/protofolio-server ./
COPY --from=web /app/dist ./dist
USER 1000:1000
EXPOSE 3000
STOPSIGNAL SIGINT
CMD ["./protofolio-server"]
