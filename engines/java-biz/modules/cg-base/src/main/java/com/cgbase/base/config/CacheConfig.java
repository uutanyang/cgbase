package com.cgbase.base.config;

import com.fasterxml.jackson.annotation.JsonAutoDetect;
import com.fasterxml.jackson.annotation.PropertyAccessor;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.jsontype.impl.LaissezFaireSubTypeValidator;
import com.fasterxml.jackson.datatype.jsr310.JavaTimeModule;
import org.springframework.cache.CacheManager;
import org.springframework.cache.annotation.EnableCaching;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
import org.springframework.data.redis.cache.RedisCacheConfiguration;
import org.springframework.data.redis.cache.RedisCacheManager;
import org.springframework.data.redis.connection.RedisConnectionFactory;
import org.springframework.data.redis.core.RedisTemplate;
import org.springframework.data.redis.serializer.GenericJackson2JsonRedisSerializer;
import org.springframework.data.redis.serializer.RedisSerializationContext;
import org.springframework.data.redis.serializer.StringRedisSerializer;

import java.time.Duration;

/**
 * 缓存配置
 *
 * <p>配置 Redis 缓存，用于流程变量、规则缓存、权限缓存等场景。</p>
 *
 * <h2>缓存策略</h2>
 * <ul>
 *   <li>流程定义缓存: 30分钟</li>
 *   <li>规则缓存: 10分钟</li>
 *   <li>权限缓存: 5分钟</li>
 *   <li>数据模型缓存: 60分钟</li>
 * </ul>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Configuration
@EnableCaching
public class CacheConfig {

    /**
     * 默认缓存过期时间
     */
    private static final Duration DEFAULT_TTL = Duration.ofMinutes(10);

    /**
     * 流程定义缓存过期时间
     */
    private static final Duration PROCESS_CACHE_TTL = Duration.ofMinutes(30);

    /**
     * 规则缓存过期时间
     */
    private static final Duration RULE_CACHE_TTL = Duration.ofMinutes(10);

    /**
     * 权限缓存过期时间
     */
    private static final Duration PERMISSION_CACHE_TTL = Duration.ofMinutes(5);

    /**
     * 数据模型缓存过期时间
     */
    private static final Duration MODEL_CACHE_TTL = Duration.ofMinutes(60);

    /**
     * Redis 模板
     */
    @Bean
    public RedisTemplate<String, Object> redisTemplate(RedisConnectionFactory connectionFactory) {
        RedisTemplate<String, Object> template = new RedisTemplate<>();
        template.setConnectionFactory(connectionFactory);

        // 使用 String 序列化 key
        StringRedisSerializer stringSerializer = new StringRedisSerializer();
        template.setKeySerializer(stringSerializer);
        template.setHashKeySerializer(stringSerializer);

        // 使用 JSON 序列化 value
        ObjectMapper mapper = new ObjectMapper();
        mapper.setVisibility(PropertyAccessor.ALL, JsonAutoDetect.Visibility.ANY);
        mapper.activateDefaultTyping(
                LaissezFaireSubTypeValidator.instance,
                ObjectMapper.DefaultTyping.NON_FINAL);
        mapper.registerModule(new JavaTimeModule());

        GenericJackson2JsonRedisSerializer jsonSerializer = new GenericJackson2JsonRedisSerializer(mapper);
        template.setValueSerializer(jsonSerializer);
        template.setHashValueSerializer(jsonSerializer);

        template.afterPropertiesSet();
        return template;
    }

    /**
     * 缓存管理器
     */
    @Bean
    public CacheManager cacheManager(RedisConnectionFactory connectionFactory) {
        // 默认缓存配置
        RedisCacheConfiguration defaultConfig = RedisCacheConfiguration.defaultCacheConfig()
                .entryTtl(DEFAULT_TTL)
                .serializeKeysWith(
                        RedisSerializationContext.SerializationPair.fromSerializer(new StringRedisSerializer()))
                .serializeValuesWith(
                        RedisSerializationContext.SerializationPair.fromSerializer(createJsonSerializer()))
                .disableCachingNullValues();

        // 各模块缓存配置
        return RedisCacheManager.builder(connectionFactory)
                .cacheDefaults(defaultConfig)
                .withCacheConfiguration("processDefinitions",
                        defaultConfig.entryTtl(PROCESS_CACHE_TTL))
                .withCacheConfiguration("rules",
                        defaultConfig.entryTtl(RULE_CACHE_TTL))
                .withCacheConfiguration("permissions",
                        defaultConfig.entryTtl(PERMISSION_CACHE_TTL))
                .withCacheConfiguration("dataModels",
                        defaultConfig.entryTtl(MODEL_CACHE_TTL))
                .build();
    }

    /**
     * 创建 JSON 序列化器
     */
    private GenericJackson2JsonRedisSerializer createJsonSerializer() {
        ObjectMapper mapper = new ObjectMapper();
        mapper.setVisibility(PropertyAccessor.ALL, JsonAutoDetect.Visibility.ANY);
        mapper.activateDefaultTyping(
                LaissezFaireSubTypeValidator.instance,
                ObjectMapper.DefaultTyping.NON_FINAL);
        mapper.registerModule(new JavaTimeModule());
        return new GenericJackson2JsonRedisSerializer(mapper);
    }
}
