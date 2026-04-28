//! SM3 密码哈希算法实现
//!
//! 基于 GM/T 0004-2012 标准，实现：
//! - SM3 哈希计算
//! - HMAC-SM3

use zeroize::Zeroize;

/// SM3 初始值 IV
const IV: [u32; 8] = [
    0x7380166f, 0x4914b2b9, 0x172442d7, 0xda8a0600,
    0xa96f30bc, 0x163138aa, 0xe38dee4d, 0xb0fb0e4e,
];

/// SM3 哈希计算器
#[derive(Clone)]
pub struct Sm3 {
    /// 当前哈希状态
    state: [u32; 8],
    /// 已处理的数据长度（字节）
    count: u64,
    /// 未处理的缓冲区
    buffer: [u8; 64],
    /// 缓冲区中的数据长度
    buffer_len: usize,
}

impl Sm3 {
    /// 创建新的 SM3 实例
    pub fn new() -> Self {
        Self {
            state: IV,
            count: 0,
            buffer: [0u8; 64],
            buffer_len: 0,
        }
    }

    /// 计算单次哈希
    pub fn hash(data: impl AsRef<[u8]>) -> [u8; 32] {
        Self::hash_bytes(data.as_ref())
    }

    /// 计算单次哈希（字节数组）
    pub fn hash_bytes(data: &[u8]) -> [u8; 32] {
        let mut sm3 = Self::new();
        sm3.update(data);
        sm3.finalize()
    }

    /// 更新数据
    pub fn update(&mut self, data: &[u8]) {
        let mut remaining = data;

        // 处理缓冲区中的数据
        if self.buffer_len > 0 {
            let space = 64 - self.buffer_len;
            if remaining.len() < space {
                self.buffer[self.buffer_len..self.buffer_len + remaining.len()]
                    .copy_from_slice(remaining);
                self.buffer_len += remaining.len();
                self.count += remaining.len() as u64;
                return;
            }

            // 填满缓冲区并处理
            self.buffer[self.buffer_len..64].copy_from_slice(&remaining[..space]);
            let block = self.buffer;
            self.compress(&block);
            self.buffer_len = 0;
            self.count += space as u64;
            remaining = &remaining[space..];
        }

        // 处理完整块
        while remaining.len() >= 64 {
            self.compress(remaining);
            self.count += 64;
            remaining = &remaining[64..];
        }

        // 剩余数据放入缓冲区
        if !remaining.is_empty() {
            self.buffer[..remaining.len()].copy_from_slice(remaining);
            self.buffer_len = remaining.len();
            self.count += remaining.len() as u64;
        }
    }

    /// 完成哈希计算
    pub fn finalize(&mut self) -> [u8; 32] {
        // 计算总长度（位）
        let total_bits = self.count * 8;

        // 添加填充位 1
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;

        // 如果缓冲区超过56字节，需要先处理一个块
        if self.buffer_len > 56 {
            // 填充剩余为0
            for i in self.buffer_len..64 {
                self.buffer[i] = 0;
            }
            let block: [u8; 64] = self.buffer;
            self.compress(&block);
            self.buffer_len = 0;
        }

        // 填充0直到56字节
        for i in self.buffer_len..56 {
            self.buffer[i] = 0;
        }

        // 添加长度（大端序，64位）
        self.buffer[56..64].copy_from_slice(&total_bits.to_be_bytes());

        // 处理最后一个块
        let block: [u8; 64] = self.buffer;
        self.compress(&block);

        // 输出哈希值
        let mut result = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            result[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }

        result
    }

    /// 压缩函数
    fn compress(&mut self, block: &[u8]) {
        // 扩展消息
        let (w, w_prime) = Self::expand_message(block);

        // 初始化工作变量
        let mut a = self.state[0];
        let mut b = self.state[1];
        let mut c = self.state[2];
        let mut d = self.state[3];
        let mut e = self.state[4];
        let mut f = self.state[5];
        let mut g = self.state[6];
        let mut h = self.state[7];

        // 64轮迭代
        for j in 0..64 {
            let tj = if j < 16 { 0x79cc4519 } else { 0x9a8d7c5a };

            // SS1 = ((A <<< 12) + E + (Tj <<< (j mod 32))) <<< 7
            let ss1 = Self::rotl32(
                Self::rotl32(a, 12).wrapping_add(e).wrapping_add(Self::rotl32(tj, j % 32)),
                7,
            );

            // SS2 = SS1 ^ (A <<< 12)
            let ss2 = ss1 ^ Self::rotl32(a, 12);

            // TT1 = FFj(A, B, C) + D + SS2 + W'[j]
            let ff_result = if j < 16 { a ^ b ^ c } else { (a & b) | (a & c) | (b & c) };
            let tt1 = ff_result.wrapping_add(d).wrapping_add(ss2).wrapping_add(w_prime[j]);

            // TT2 = GGj(E, F, G) + H + SS1 + W[j]
            let gg_result = if j < 16 { e ^ f ^ g } else { (e & f) | (!e & g) };
            let tt2 = gg_result.wrapping_add(h).wrapping_add(ss1).wrapping_add(w[j]);

            // 更新工作变量
            d = c;
            c = Self::rotl32(b, 9);
            b = a;
            a = tt1;
            h = g;
            g = Self::rotl32(f, 19);
            f = e;
            e = Self::p0(tt2);
        }

        // 更新状态
        self.state[0] ^= a;
        self.state[1] ^= b;
        self.state[2] ^= c;
        self.state[3] ^= d;
        self.state[4] ^= e;
        self.state[5] ^= f;
        self.state[6] ^= g;
        self.state[7] ^= h;
    }

    /// 消息扩展
    fn expand_message(block: &[u8]) -> ([u32; 68], [u32; 64]) {
        let mut w = [0u32; 68];
        let mut w_prime = [0u32; 64];

        // W0 ~ W15: 从消息块解析
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }

        // W16 ~ W67
        for j in 16..68 {
            w[j] = Self::p1(
                w[j - 16] ^ w[j - 9] ^ Self::rotl32(w[j - 3], 15)
            ) ^ Self::rotl32(w[j - 13], 7) ^ w[j - 6];
        }

        // W'0 ~ W'63: W'[j] = W[j] ^ W[j+4]
        for j in 0..64 {
            w_prime[j] = w[j] ^ w[j + 4];
        }

        (w, w_prime)
    }

    /// 置换函数 P0
    #[inline]
    fn p0(x: u32) -> u32 {
        x ^ Self::rotl32(x, 9) ^ Self::rotl32(x, 17)
    }

    /// 置换函数 P1
    #[inline]
    fn p1(x: u32) -> u32 {
        x ^ Self::rotl32(x, 15) ^ Self::rotl32(x, 23)
    }

    /// 循环左移
    #[inline]
    fn rotl32(x: u32, n: usize) -> u32 {
        let n = n % 32;
        if n == 0 { x } else { (x << n) | (x >> (32 - n)) }
    }
}

impl Default for Sm3 {
    fn default() -> Self {
        Self::new()
    }
}

/// HMAC-SM3 实现
#[derive(Clone)]
pub struct Sm3Hmac {
    inner: Sm3,
    outer: Sm3,
}

impl Sm3Hmac {
    /// 创建 HMAC-SM3
    pub fn new(key: &[u8]) -> Self {
        let key = if key.len() > 64 {
            let hash = Sm3::hash_bytes(key);
            let mut k = [0u8; 64];
            k[..32].copy_from_slice(&hash);
            k
        } else {
            let mut k = [0u8; 64];
            k[..key.len()].copy_from_slice(key);
            k
        };

        let mut inner_key = [0u8; 64];
        let mut outer_key = [0u8; 64];

        for i in 0..64 {
            inner_key[i] = key[i] ^ 0x36;
            outer_key[i] = key[i] ^ 0x5c;
        }

        let mut inner = Sm3::new();
        inner.update(&inner_key);

        let mut outer = Sm3::new();
        outer.update(&outer_key);

        Self { inner, outer }
    }

    /// 计算 HMAC
    pub fn hmac(key: &[u8], data: &[u8]) -> [u8; 32] {
        let mut hmac = Self::new(key);
        hmac.update(data);
        hmac.finalize()
    }

    /// 更新数据
    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    /// 完成 HMAC 计算
    pub fn finalize(&mut self) -> [u8; 32] {
        let inner_hash = self.inner.finalize();
        self.outer.update(&inner_hash);
        self.outer.finalize()
    }

    /// 验证 HMAC
    pub fn verify(key: &[u8], data: &[u8], expected: &[u8]) -> crate::error::Result<bool> {
        if expected.len() != 32 {
            return Err(crate::error::Error::Sm3Hmac("HMAC长度必须为32字节".into()));
        }
        let computed = Self::hmac(key, data);
        Ok(computed == expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SM3 标准测试向量
    /// 输入: "abc"
    /// 输出: 66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0
    #[test]
    fn test_sm3_standard_vector_abc() {
        let hash = Sm3::hash("abc");
        let expected = "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0";
        assert_eq!(hex::encode(hash), expected);
    }

    #[test]
    fn test_sm3_empty() {
        let hash = Sm3::hash("");
        assert_eq!(hash.len(), 32);
    }

    #[test]
    fn test_sm3_streaming() {
        let mut sm3 = Sm3::new();
        sm3.update(b"ab");
        sm3.update(b"c");
        let hash1 = sm3.finalize();

        let hash2 = Sm3::hash("abc");
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_hmac_sm3() {
        let key = b"test_key";
        let data = b"test_data";

        let hmac1 = Sm3Hmac::hmac(key, data);
        let mut hmac = Sm3Hmac::new(key);
        hmac.update(data);
        let hmac2 = hmac.finalize();

        assert_eq!(hmac1, hmac2);
        assert_eq!(hmac1.len(), 32);
    }

    #[test]
    fn test_sm3_long_input() {
        let input = "abcd".repeat(16);
        let hash = Sm3::hash(&input);
        assert_eq!(hash.len(), 32);
    }
}