package com.cgbase.common.util;

import java.util.UUID;
import java.util.concurrent.ThreadLocalRandom;

/**
 * ID 生成器工具类
 *
 * <p>提供多种 ID 生成策略。</p>
 *
 * <h2>生成策略</h2>
 * <ul>
 *   <li>UUID: 标准 UUID (32位十六进制)</li>
 *   <li>Snowflake: 雪花算法 ID (64位长整型)</li>
 *   <li>ShortUUID: 短 UUID (22位 Base64)</li>
 * </ul>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
public final class IdGenerator {

    private IdGenerator() {
        throw new UnsupportedOperationException("Utility class");
    }

    /**
     * 生成标准 UUID (无横杠)
     */
    public static String uuid() {
        return UUID.randomUUID().toString().replace("-", "");
    }

    /**
     * 生成带横杠的 UUID
     */
    public static String uuidWithDash() {
        return UUID.randomUUID().toString();
    }

    /**
     * 生成短 UUID (22位 Base64)
     */
    public static String shortUuid() {
        UUID uuid = UUID.randomUUID();
        long mostSig = uuid.getMostSignificantBits();
        long leastSig = uuid.getLeastSignificantBits();

        // 使用 Base64 URL-safe 编码
        String encoded = java.util.Base64.getUrlEncoder()
                .withoutPadding()
                .encodeToString(longToBytes(mostSig, leastSig));

        return encoded.substring(0, 22);
    }

    /**
     * 生成雪花算法 ID
     *
     * <p>使用默认工作节点 ID (0)。</p>
     */
    public static long snowflake() {
        return snowflake(0);
    }

    /**
     * 生成雪花算法 ID
     *
     * @param workerId 工作节点 ID (0-1023)
     */
    public static long snowflake(long workerId) {
        return SnowflakeIdGenerator.nextId(workerId);
    }

    /**
     * 生成业务 ID (前缀 + 雪花 ID)
     *
     * @param prefix 业务前缀
     */
    public static String businessId(String prefix) {
        return prefix + snowflake();
    }

    /**
     * 生成随机字符串
     *
     * @param length 长度
     */
    public static String randomString(int length) {
        String chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        ThreadLocalRandom random = ThreadLocalRandom.current();
        StringBuilder sb = new StringBuilder(length);
        for (int i = 0; i < length; i++) {
            sb.append(chars.charAt(random.nextInt(chars.length())));
        }
        return sb.toString();
    }

    /**
     * 生成随机数字字符串
     *
     * @param length 长度
     */
    public static String randomNumeric(int length) {
        ThreadLocalRandom random = ThreadLocalRandom.current();
        StringBuilder sb = new StringBuilder(length);
        for (int i = 0; i < length; i++) {
            sb.append(random.nextInt(10));
        }
        return sb.toString();
    }

    /**
     * 将两个 long 转换为字节数组
     */
    private static byte[] longToBytes(long mostSig, long leastSig) {
        byte[] buffer = new byte[16];
        for (int i = 0; i < 8; i++) {
            buffer[i] = (byte) (mostSig >>> (8 * (7 - i)));
            buffer[i + 8] = (byte) (leastSig >>> (8 * (7 - i)));
        }
        return buffer;
    }

    /**
     * 雪花算法 ID 生成器
     *
     * <p>64位 ID 结构:</p>
     * <ul>
     *   <li>1位: 符号位 (始终为0)</li>
     *   <li>41位: 时间戳 (毫秒)</li>
     *   <li>10位: 工作节点 ID</li>
     *   <li>12位: 序列号</li>
     * </ul>
     */
    static class SnowflakeIdGenerator {

        private static final long EPOCH = 1704067200000L; // 2024-01-01 00:00:00

        private static final long WORKER_ID_BITS = 10L;
        private static final long SEQUENCE_BITS = 12L;

        private static final long MAX_WORKER_ID = ~(-1L << WORKER_ID_BITS);
        private static final long MAX_SEQUENCE = ~(-1L << SEQUENCE_BITS);

        private static final long WORKER_ID_SHIFT = SEQUENCE_BITS;
        private static final long TIMESTAMP_SHIFT = SEQUENCE_BITS + WORKER_ID_BITS;

        private static long lastTimestamp = -1L;
        private static long sequence = 0L;

        synchronized static long nextId(long workerId) {
            if (workerId < 0 || workerId > MAX_WORKER_ID) {
                throw new IllegalArgumentException(
                        "Worker ID 必须在 0-" + MAX_WORKER_ID + " 之间");
            }

            long timestamp = System.currentTimeMillis();

            if (timestamp < lastTimestamp) {
                throw new IllegalStateException(
                        "时钟回拨异常: lastTimestamp=" + lastTimestamp + ", timestamp=" + timestamp);
            }

            if (timestamp == lastTimestamp) {
                sequence = (sequence + 1) & MAX_SEQUENCE;
                if (sequence == 0) {
                    timestamp = waitNextMillis(lastTimestamp);
                }
            } else {
                sequence = 0L;
            }

            lastTimestamp = timestamp;

            return ((timestamp - EPOCH) << TIMESTAMP_SHIFT)
                    | (workerId << WORKER_ID_SHIFT)
                    | sequence;
        }

        private static long waitNextMillis(long lastTimestamp) {
            long timestamp = System.currentTimeMillis();
            while (timestamp <= lastTimestamp) {
                timestamp = System.currentTimeMillis();
            }
            return timestamp;
        }
    }
}
