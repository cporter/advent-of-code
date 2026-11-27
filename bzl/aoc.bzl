load("@rules_cc//cc:defs.bzl", "cc_binary")
load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_test")

def aoc(day, linkopts = [], deps = []):
    cc_binary(
        name = "day{}".format(day),
        srcs = ["day{}.cpp".format(day)],
        deps = ["//prelude:prelude", "@fmt//:fmt", "@spdlog//:spdlog"] + deps,
        linkopts = linkopts,
    )

def aoc_rs(day, deps = []):
    name = "day{}".format(day)
    src = "day{}.rs".format(day)

    rust_binary(
        name = name,
        srcs = [src],
        deps = [
            "//prelude_rs",
            "@crates//:anyhow",
            "@crates//:itertools",
            "@crates//:pathfinding",
            "@crates//:regex",
            "@crates//:rustc-hash",
        ] + deps,
    )

    rust_test(
        name = "{}_test".format(name),
        crate = ":{}".format(name),
    )
