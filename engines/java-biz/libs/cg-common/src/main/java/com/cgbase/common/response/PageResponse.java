package com.cgbase.common.response;

import com.fasterxml.jackson.annotation.JsonInclude;
import lombok.Data;
import lombok.NoArgsConstructor;
import lombok.AllArgsConstructor;
import lombok.Builder;

import java.io.Serializable;
import java.util.List;

/**
 * 分页响应
 *
 * <p>用于列表查询接口的分页数据封装。</p>
 *
 * <h2>响应格式</h2>
 * <pre>
 * {
 *   "records": [...],
 *   "total": 100,
 *   "page": 1,
 *   "size": 20,
 *   "pages": 5
 * }
 * </pre>
 *
 * @param <T> 数据类型
 * @author CGBase Team
 * @since 0.1.0
 */
@Data
@Builder
@NoArgsConstructor
@AllArgsConstructor
@JsonInclude(JsonInclude.Include.NON_NULL)
public class PageResponse<T> implements Serializable {

    private static final long serialVersionUID = 1L;

    /**
     * 数据列表
     */
    private List<T> records;

    /**
     * 总记录数
     */
    private Long total;

    /**
     * 当前页码
     */
    private Integer page;

    /**
     * 每页大小
     */
    private Integer size;

    /**
     * 总页数
     */
    private Integer pages;

    /**
     * 创建分页响应
     */
    public static <T> PageResponse<T> of(List<T> records, Long total, Integer page, Integer size) {
        return PageResponse.<T>builder()
                .records(records)
                .total(total)
                .page(page)
                .size(size)
                .pages((int) Math.ceil((double) total / size))
                .build();
    }

    /**
     * 创建空分页响应
     */
    public static <T> PageResponse<T> empty(Integer page, Integer size) {
        return PageResponse.<T>builder()
                .records(List.of())
                .total(0L)
                .page(page)
                .size(size)
                .pages(0)
                .build();
    }
}
