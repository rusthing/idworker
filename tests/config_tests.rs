#[cfg(test)]
mod config_tests {
    use idworker::IdWorkerConfig;

    #[test]
    fn test_new_config() {
        IdWorkerConfig::builder().build().unwrap();
        IdWorkerConfig::builder()
            .epoch(1)
            .data_center(7)
            .data_center_bits(3)
            .node(1)
            .node_bits(1)
            .build()
            .expect("Fail to build");
    }

    /// `epoch` 按 `epoch_precision` 的单位计数，校验时必须先把当前时间换算到同一量纲；
    /// 早先的实现直接拿毫秒的 `now` 比较，会把默认精度下合法的 epoch 误判成未来时间。
    #[test]
    fn test_epoch_is_compared_in_timestamp_units() {
        assert_eq!(IdWorkerConfig::default().epoch, 17_908_128_000_000);

        // 0.1ms 单位（毫秒值 × 10）的合法 epoch 必须能过校验
        IdWorkerConfig::builder()
            .epoch(17_672_256_000_000)
            .build()
            .expect("0.1ms 单位的 epoch 应通过校验");

        // 同一量纲下真正超过当前时间（约 2033 年）才应被拒
        assert!(
            IdWorkerConfig::builder()
                .epoch(20_000_000_000_000)
                .build()
                .is_err()
        );
    }

    #[test]
    #[should_panic]
    fn test_data_center_out_of_range1() {
        IdWorkerConfig::builder()
            .data_center(0)
            .data_center_bits(9)
            .build()
            .expect("Fail to set data center"); // 超出范围的数据中心ID
    }

    #[test]
    #[should_panic]
    fn test_data_center_out_of_range2() {
        IdWorkerConfig::builder()
            .data_center(8)
            .data_center_bits(3)
            .build()
            .expect("Fail to set data center"); // 超出范围的数据中心ID
    }

    #[test]
    #[should_panic]
    fn test_node_out_of_range1() {
        IdWorkerConfig::builder()
            .node(0)
            .node_bits(9)
            .build()
            .expect("Fail to set node"); // 超出范围的node ID
    }

    #[test]
    #[should_panic]
    fn test_node_out_of_range2() {
        IdWorkerConfig::builder()
            .node(1)
            .node_bits(0)
            .build()
            .expect("Fail to set node"); // 超出范围的node ID
    }
}
