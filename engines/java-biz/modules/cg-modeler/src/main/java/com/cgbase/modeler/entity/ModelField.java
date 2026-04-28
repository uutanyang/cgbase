package com.cgbase.modeler.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;
import lombok.Builder;
import lombok.NoArgsConstructor;
import lombok.AllArgsConstructor;

import java.io.Serializable;
import java.time.LocalDateTime;

/**
 * 字段定义实体
 *
 * <p>表示数据模型中的一个字段。</p>
 *
 * <h2>字段类型</h2>
 *
 * <table>
 *   <tr><th>类型</th><th>说明</th></tr>
 *   <tr><td>STRING</td><td>字符串</td></tr>
 *   <tr><td>NUMBER</td><td>数字</td></tr>
 *   <tr><td>DATE</td><td>日期</td></tr>
 *   <tr><td>DATETIME</td><td>日期时间</td></tr>
 *   <tr><td>BOOLEAN</td><td>布尔</td></tr>
 *   <tr><td>TEXT</td><td>长文本</td></tr>
 *   <tr><td>SPATIAL</td><td>空间字段 (Point/LineString/Polygon)</td></tr>
 *   <tr><td>TIMESERIES</td><td>时序绑定字段</td></tr>
 *   <tr><td>FORMULA</td><td>公式字段</td></tr>
 *   <tr><td>ATTACHMENT</td><td>附件</td></tr>
 * </table>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Data
@Builder
@NoArgsConstructor
@AllArgsConstructor
@TableName("cg_model_field")
public class ModelField implements Serializable {

    private static final long serialVersionUID = 1L;

    /**
     * 主键 ID
     */
    @TableId(type = IdType.ASSIGN_ID)
    private Long id;

    /**
     * 模型 ID
     */
    private Long modelId;

    /**
     * 字段名称
     */
    private String name;

    /**
     * 字段编码
     */
    private String code;

    /**
     * 字段类型
     */
    private String fieldType;

    /**
     * 字段长度
     */
    private Integer length;

    /**
     * 精度 (数字类型)
     */
    private Integer precision;

    /**
     * 是否必填
     */
    private Boolean required;

    /**
     * 默认值
     */
    private String defaultValue;

    /**
     * 字段描述
     */
    private String description;

    /**
     * 排序序号
     */
    private Integer sortOrder;

    /**
     * 是否加密
     */
    private Boolean encrypted;

    /**
     * 公式表达式 (公式字段)
     */
    private String formula;

    /**
     * 空间类型 (空间字段: Point/LineString/Polygon)
     */
    private String spatialType;

    /**
     * 坐标系 (空间字段)
     */
    private String srid;

    /**
     * 时序数据源 (时序字段)
     */
    private String timeseriesSource;

    /**
     * 降采样策略 (时序字段)
     */
    private String downsampling;

    /**
     * 创建时间
     */
    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdTime;

    /**
     * 更新时间
     */
    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedTime;

    /**
     * 逻辑删除标记
     */
    @TableLogic
    private Integer deleted;
}
