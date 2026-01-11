/**
 * 工具函数集合
 */

/**
 * 格式化时长为 MM:SS 格式
 * @param {number} seconds - 秒数
 * @returns {string} 格式化后的时长字符串
 */
export function formatDuration(seconds) {
  const mins = Math.floor(seconds / 60);
  const secs = Math.floor(seconds % 60);
  return `${mins.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`;
}

/**
 * 生成唯一ID
 * @returns {number} 唯一ID
 */
export function generateId() {
  return Date.now();
}

/**
 * 生成格式化的文件名
 * @param {string} extension - 文件扩展名
 * @returns {string} 格式化的文件名
 */
export function generateFileName(extension = 'jpg') {
  const now = new Date();
  return now.toISOString().slice(0, 19).replace(/:/g, '-').replace('T', ' ') + `.${extension}`;
}
