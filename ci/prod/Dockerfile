FROM rust:1.92-alpine3.23 as builder

RUN apk update && \
    apk add --no-cache curl libc-dev

WORKDIR /work
COPY . .

RUN --mount=type=cache,id=zone404_target,target=/work/target \
    --mount=type=cache,id=zone404_cargo,target=/cargo_home \
    CARGO_HOME=/cargo_home cargo build --release && \
    mkdir /app && \
    cp /work/target/release/hytale-webmap /app/ && \
    cp -r /work/index.html /app/index.html

FROM alpine:3.23 as runner

WORKDIR /app

COPY --from=builder /app /app

ENV RUST_LOG="info"
EXPOSE 8080

CMD ["/app/hytale-webmap"]
