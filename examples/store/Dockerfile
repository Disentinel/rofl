# The engine and its tree, for the pods of compose.yml. Built from the root of the tree:
#   docker compose -f examples/store/compose.yml build
FROM rust:1.95 AS build
WORKDIR /rofl
COPY . .
RUN cd rust && cargo build --release -p rofl --bin rofl

FROM debian:bookworm-slim
COPY --from=build /rofl /rofl
RUN rm -rf /rofl/rust/target && mkdir -p /rofl/rust/target/release
COPY --from=build /rofl/rust/target/release/rofl /rofl/rust/target/release/rofl
ENV PATH=/rofl/rust/target/release:$PATH XDG_CACHE_HOME=/cache
WORKDIR /rofl
CMD ["sleep", "infinity"]
