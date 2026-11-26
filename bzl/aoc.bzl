load("@rules_cc//cc:defs.bzl", "cc_binary")

def aoc(day, linkopts = [], deps = []):
    cc_binary(
        name = "day{}".format(day),
        srcs = ["day{}.cpp".format(day)],
        deps = ["//prelude:prelude", "@fmt//:fmt", "@spdlog//:spdlog"] + deps,
        linkopts = linkopts,
    )
