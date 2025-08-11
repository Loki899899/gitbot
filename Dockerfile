FROM rust:1.89 AS builder

RUN USER=root cargo new --bin gitbot
WORKDIR /gitbot

COPY ./Cargo.* .

RUN cargo build --release && rm src/*.rs

COPY ./src ./src

RUN rm ./target/release/deps/gitbot* && cargo build --release

# FROM scratch
# FROM gcr.io/distroless/cc
FROM rust:1.89
COPY --from=builder /gitbot/target/release/gitbot .
CMD ["./gitbot"]