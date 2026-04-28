package com.cgbase.common.util;

import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.time.temporal.ChronoUnit;

/**
 * 日期时间工具类
 *
 * <p>提供常用的日期时间操作方法。</p>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
public final class DateUtils {

    private DateUtils() {
        throw new UnsupportedOperationException("Utility class");
    }

    /**
     * 标准日期时间格式
     */
    public static final DateTimeFormatter STANDARD_FORMATTER =
            DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm:ss");

    /**
     * 标准日期格式
     */
    public static final DateTimeFormatter DATE_FORMATTER =
            DateTimeFormatter.ofPattern("yyyy-MM-dd");

    /**
     * 标准时间格式
     */
    public static final DateTimeFormatter TIME_FORMATTER =
            DateTimeFormatter.ofPattern("HH:mm:ss");

    /**
     * 当前时间字符串
     */
    public static String now() {
        return LocalDateTime.now().format(STANDARD_FORMATTER);
    }

    /**
     * 当前日期字符串
     */
    public static String today() {
        return LocalDateTime.now().format(DATE_FORMATTER);
    }

    /**
     * 格式化日期时间
     */
    public static String format(LocalDateTime dateTime) {
        return dateTime.format(STANDARD_FORMATTER);
    }

    /**
     * 格式化日期时间 (自定义格式)
     */
    public static String format(LocalDateTime dateTime, String pattern) {
        return dateTime.format(DateTimeFormatter.ofPattern(pattern));
    }

    /**
     * 解析日期时间
     */
    public static LocalDateTime parse(String dateTimeStr) {
        return LocalDateTime.parse(dateTimeStr, STANDARD_FORMATTER);
    }

    /**
     * 计算两个时间之间的天数差
     */
    public static long daysBetween(LocalDateTime start, LocalDateTime end) {
        return ChronoUnit.DAYS.between(start, end);
    }

    /**
     * 计算两个时间之间的小时差
     */
    public static long hoursBetween(LocalDateTime start, LocalDateTime end) {
        return ChronoUnit.HOURS.between(start, end);
    }

    /**
     * 计算两个时间之间的分钟差
     */
    public static long minutesBetween(LocalDateTime start, LocalDateTime end) {
        return ChronoUnit.MINUTES.between(start, end);
    }

    /**
     * 判断是否在指定时间范围内
     */
    public static boolean isBetween(LocalDateTime time, LocalDateTime start, LocalDateTime end) {
        return !time.isBefore(start) && !time.isAfter(end);
    }

    /**
     * 获取指定天数后的时间
     */
    public static LocalDateTime plusDays(LocalDateTime time, long days) {
        return time.plusDays(days);
    }

    /**
     * 获取指定天数前的时间
     */
    public static LocalDateTime minusDays(LocalDateTime time, long days) {
        return time.minusDays(days);
    }

    /**
     * 判断是否是工作日 (周一到周五)
     */
    public static boolean isWeekday(LocalDateTime dateTime) {
        return dateTime.getDayOfWeek().getValue() >= 1 && dateTime.getDayOfWeek().getValue() <= 5;
    }

    /**
     * 判断是否是工作时间 (9:00-18:00)
     */
    public static boolean isWorkingHours(LocalDateTime dateTime) {
        int hour = dateTime.getHour();
        return hour >= 9 && hour < 18;
    }
}
