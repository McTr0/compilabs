# Compilabs

用 Rust 和 egui 编写的编译原理实验，支持 NFA 和 DFA 可视化、词法分析、文法转换、LL(1) 和 SLR(1) 分析，以及语法制导翻译。

## 运行

安装 Rust 和 Cargo 后，在仓库根目录执行以下命令。

```sh
cargo run --locked
```

可以在「NFA → DFA」页构建转换表，然后在「词法分析」页加载示例程序并查看 Token 输出。示例和配置位于 `src/config/`。

## 测试

```sh
cargo test --locked
```

## 许可证

[MIT](LICENSE)
