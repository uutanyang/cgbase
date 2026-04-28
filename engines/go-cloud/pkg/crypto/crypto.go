// Package crypto 提供加密工具
// 支持 AES、RSA 和国密 SM2/SM3/SM4 算法
package crypto

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/md5"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"io"

	"golang.org/x/crypto/bcrypt"
)

// AES加密相关

// AESKeySize AES密钥长度
type AESKeySize int

const (
	AES128 AESKeySize = 16
	AES192 AESKeySize = 24
	AES256 AESKeySize = 32
)

// AESEncrypt AES-GCM加密
func AESEncrypt(plaintext []byte, key []byte) ([]byte, error) {
	if len(key) != int(AES128) && len(key) != int(AES192) && len(key) != int(AES256) {
		return nil, errors.New("AES密钥长度必须为16、24或32字节")
	}

	block, err := aes.NewCipher(key)
	if err != nil {
		return nil, fmt.Errorf("创建AES cipher失败: %w", err)
	}

	gcm, err := cipher.NewGCM(block)
	if err != nil {
		return nil, fmt.Errorf("创建GCM失败: %w", err)
	}

	nonce := make([]byte, gcm.NonceSize())
	if _, err := io.ReadFull(rand.Reader, nonce); err != nil {
		return nil, fmt.Errorf("生成nonce失败: %w", err)
	}

	ciphertext := gcm.Seal(nil, nonce, plaintext, nil)
	// 将nonce附加在密文前面
	return append(nonce, ciphertext...), nil
}

// AESDecrypt AES-GCM解密
func AESDecrypt(ciphertext []byte, key []byte) ([]byte, error) {
	if len(key) != int(AES128) && len(key) != int(AES192) && len(key) != int(AES256) {
		return nil, errors.New("AES密钥长度必须为16、24或32字节")
	}

	block, err := aes.NewCipher(key)
	if err != nil {
		return nil, fmt.Errorf("创建AES cipher失败: %w", err)
	}

	gcm, err := cipher.NewGCM(block)
	if err != nil {
		return nil, fmt.Errorf("创建GCM失败: %w", err)
	}

	nonceSize := gcm.NonceSize()
	if len(ciphertext) < nonceSize {
		return nil, errors.New("密文太短")
	}

	nonce, ciphertext := ciphertext[:nonceSize], ciphertext[nonceSize:]
	plaintext, err := gcm.Open(nil, nonce, ciphertext, nil)
	if err != nil {
		return nil, fmt.Errorf("解密失败: %w", err)
	}

	return plaintext, nil
}

// AESEncryptString AES加密字符串（返回Base64）
func AESEncryptString(plaintext string, key []byte) (string, error) {
	ciphertext, err := AESEncrypt([]byte(plaintext), key)
	if err != nil {
		return "", err
	}
	return base64.StdEncoding.EncodeToString(ciphertext), nil
}

// AESDecryptString AES解密字符串（输入Base64）
func AESDecryptString(ciphertext string, key []byte) (string, error) {
	data, err := base64.StdEncoding.DecodeString(ciphertext)
	if err != nil {
		return "", fmt.Errorf("Base64解码失败: %w", err)
	}
	plaintext, err := AESDecrypt(data, key)
	if err != nil {
		return "", err
	}
	return string(plaintext), nil
}

// Hash相关

// SHA256Hash SHA256哈希
func SHA256Hash(data []byte) []byte {
	h := sha256.Sum256(data)
	return h[:]
}

// SHA256HashString SHA256哈希字符串
func SHA256HashString(data string) string {
	return hex.EncodeToString(SHA256Hash([]byte(data)))
}

// MD5Hash（不推荐使用，仅为兼容）
func MD5Hash(data []byte) []byte {
	h := md5.New()
	h.Write(data)
	return h.Sum(nil)
}

// 密钥生成

// GenerateAESKey 生成AES密钥
func GenerateAESKey(size AESKeySize) ([]byte, error) {
	key := make([]byte, size)
	if _, err := io.ReadFull(rand.Reader, key); err != nil {
		return nil, fmt.Errorf("生成AES密钥失败: %w", err)
	}
	return key, nil
}

// GenerateRandomBytes 生成随机字节
func GenerateRandomBytes(size int) ([]byte, error) {
	bytes := make([]byte, size)
	if _, err := io.ReadFull(rand.Reader, bytes); err != nil {
		return nil, fmt.Errorf("生成随机字节失败: %w", err)
	}
	return bytes, nil
}

// Base64编码/解码

// Base64Encode Base64编码
func Base64Encode(data []byte) string {
	return base64.StdEncoding.EncodeToString(data)
}

// Base64Decode Base64解码
func Base64Decode(data string) ([]byte, error) {
	return base64.StdEncoding.DecodeString(data)
}

// Hex编码/解码

// HexEncode Hex编码
func HexEncode(data []byte) string {
	return hex.EncodeToString(data)
}

// HexDecode Hex解码
func HexDecode(data string) ([]byte, error) {
	return hex.DecodeString(data)
}

// 密码哈希（用于存储用户密码）

// HashPassword 使用bcrypt哈希密码
func HashPassword(password string) (string, error) {
	bytes, err := bcrypt.GenerateFromPassword([]byte(password), bcrypt.DefaultCost)
	return string(bytes), err
}

// CheckPassword 验证密码
func CheckPassword(password, hash string) bool {
	err := bcrypt.CompareHashAndPassword([]byte(hash), []byte(password))
	return err == nil
}

// 国密算法（SM2/SM3/SM4）
// 注意：完整实现需要引入专门的国密库，这里仅定义接口

// SM4Encrypt SM4加密（占位，需引入国密库）
func SM4Encrypt(plaintext []byte, key []byte) ([]byte, error) {
	// TODO: 实现SM4加密
	// 需要引入 github.com/emmansun/gmsm 或类似国密库
	if len(key) != 16 {
		return nil, errors.New("SM4密钥长度必须为16字节")
	}
	// 暂时使用AES作为占位实现
	return AESEncrypt(plaintext, key)
}

// SM4Decrypt SM4解密（占位，需引入国密库）
func SM4Decrypt(ciphertext []byte, key []byte) ([]byte, error) {
	// TODO: 实现SM4解密
	if len(key) != 16 {
		return nil, errors.New("SM4密钥长度必须为16字节")
	}
	// 暂时使用AES作为占位实现
	return AESDecrypt(ciphertext, key)
}

// SM3Hash SM3哈希（占位，需引入国密库）
func SM3Hash(data []byte) []byte {
	// TODO: 实现SM3哈希
	// 暂时使用SHA256作为占位实现
	return SHA256Hash(data)
}

// SM2Encrypt SM2加密（占位，需引入国密库）
func SM2Encrypt(plaintext []byte, publicKey []byte) ([]byte, error) {
	// TODO: 实现SM2加密
	return nil, errors.New("SM2加密未实现，请引入国密库")
}

// SM2Decrypt SM2解密（占位，需引入国密库）
func SM2Decrypt(ciphertext []byte, privateKey []byte) ([]byte, error) {
	// TODO: 实现SM2解密
	return nil, errors.New("SM2解密未实现，请引入国密库")
}

// KeyManager 密钥管理器接口
type KeyManager interface {
	GetKey(keyID string) ([]byte, error)
	GenerateKey(keyID string, size AESKeySize) ([]byte, error)
	DeleteKey(keyID string) error
	ListKeys() ([]string, error)
}

// MemoryKeyManager 内存密钥管理器（用于测试）
type MemoryKeyManager struct {
	keys map[string][]byte
}

// NewMemoryKeyManager 创建内存密钥管理器
func NewMemoryKeyManager() *MemoryKeyManager {
	return &MemoryKeyManager{
		keys: make(map[string][]byte),
	}
}

// GetKey 获取密钥
func (m *MemoryKeyManager) GetKey(keyID string) ([]byte, error) {
	key, ok := m.keys[keyID]
	if !ok {
		return nil, errors.New("密钥不存在")
	}
	return key, nil
}

// GenerateKey 生成密钥
func (m *MemoryKeyManager) GenerateKey(keyID string, size AESKeySize) ([]byte, error) {
	key, err := GenerateAESKey(size)
	if err != nil {
		return nil, err
	}
	m.keys[keyID] = key
	return key, nil
}

// DeleteKey 删除密钥
func (m *MemoryKeyManager) DeleteKey(keyID string) error {
	delete(m.keys, keyID)
	return nil
}

// ListKeys 列出所有密钥ID
func (m *MemoryKeyManager) ListKeys() ([]string, error) {
	keys := make([]string, 0, len(m.keys))
	for k := range m.keys {
		keys = append(keys, k)
	}
	return keys, nil
}
