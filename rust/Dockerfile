# Build dari root projek: docker build -f rust/Dockerfile .
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY rust/ ./
RUN cargo build --release --locked

FROM scratch
WORKDIR /app
COPY --from=build /app/target/release/protofolio-server ./
COPY rust/static ./rust/static
COPY public ./public
USER 1000:1000
EXPOSE 3000
STOPSIGNAL SIGINT
CMD ["./protofolio-server"]
