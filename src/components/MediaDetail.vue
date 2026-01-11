<template>
  <!-- 媒体详情视图 -->
  <div v-if="visible && currentMedia" class="media-detail-modal" @click="close">
    <div class="media-detail" @click.stop>
      <div class="media-detail-header">
        <button class="close-btn" @click="close">×</button>
        <div class="media-position">
          {{ currentIndex + 1 }} / {{ photos.length }}
        </div>
      </div>
      
      <div class="media-detail-content">
        <!-- 图片显示 -->
        <div class="media-image-container">
          <img :src="currentMedia.url" :alt="currentMedia.fileName" class="media-image" />
        </div>
        
        <!-- 媒体元数据 -->
        <div class="media-metadata">
          <h3>{{ currentMedia.fileName }}</h3>
          <div class="metadata-info">
            <div class="metadata-item">
              <span class="label">类型:</span>
              <span class="value">照片</span>
            </div>
            <div class="metadata-item">
              <span class="label">创建时间:</span>
              <span class="value">{{ new Date(currentMedia.timestamp).toLocaleString() }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, watch } from "vue";

// 定义属性
const props = defineProps({
  photos: {
    type: Array,
    default: () => []
  },
  currentIndex: {
    type: Number,
    default: 0
  },
  visible: {
    type: Boolean,
    default: false
  }
});

// 定义事件
const emit = defineEmits(['close', 'navigate']);

// 计算当前媒体
const currentMedia = ref(null);

// 监听属性变化，更新当前媒体
watch(() => props.currentIndex, (newIndex) => {
  if (props.photos[newIndex]) {
    currentMedia.value = props.photos[newIndex];
  }
});

watch(() => props.visible, (newVal) => {
  if (newVal) {
    currentMedia.value = props.photos[props.currentIndex];
  }
});

watch(() => props.photos, (newPhotos) => {
  if (newPhotos[props.currentIndex]) {
    currentMedia.value = newPhotos[props.currentIndex];
  }
}, { deep: true });

/**
 * 关闭媒体详情
 */
function close() {
  emit('close');
}

/**
 * 导航到上一个/下一个媒体
 * @param {number} direction - 导航方向，-1表示上一个，1表示下一个
 */
function navigate(direction) {
  emit('navigate', direction);
}
</script>

<style scoped>
/* 媒体详情视图样式 */
.media-detail-modal {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  background-color: rgba(0, 0, 0, 0.95);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 2000;
  animation: fadeIn 0.3s ease;
}

.media-detail {
  width: 95%;
  height: 95%;
  background-color: #1a1a1a;
  border-radius: 12px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  animation: slideIn 0.3s ease;
  transition: opacity 0.3s ease;
}

.media-image-container {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2rem;
  background-color: #0a0a0a;
  overflow: hidden;
  transition: opacity 0.3s ease;
}

.media-detail-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1.5rem;
  background-color: #2a2a2a;
  border-bottom: 1px solid #3a3a3a;
}

.media-position {
  color: white;
  font-size: 1rem;
  font-weight: bold;
  background-color: rgba(255, 255, 255, 0.1);
  padding: 0.5rem 1rem;
  border-radius: 20px;
}

.media-detail-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.media-image {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
  border-radius: 8px;
  transition: transform 0.3s ease;
}

.media-metadata {
  padding: 1.5rem;
  background-color: #2a2a2a;
  border-top: 1px solid #3a3a3a;
}

.media-metadata h3 {
  margin-bottom: 1rem;
  color: white;
  font-size: 1.25rem;
}

.metadata-info {
  display: flex;
  flex-wrap: wrap;
  gap: 1.5rem;
}

.metadata-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.metadata-item .label {
  color: #aaa;
  font-size: 0.875rem;
  font-weight: bold;
}

.metadata-item .value {
  color: white;
  font-size: 0.875rem;
}

/* 动画 */
@keyframes fadeIn {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@keyframes slideIn {
  from {
    opacity: 0;
    transform: translateY(20px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

/* 响应式设计 */
@media (max-width: 768px) {
  .media-detail {
    width: 100%;
    height: 100%;
    border-radius: 0;
  }
  
  .media-image-container {
    padding: 1rem;
  }
  
  .metadata-info {
    flex-direction: column;
    gap: 1rem;
  }
}
</style>
