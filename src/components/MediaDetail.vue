<template>
  <!-- 媒体详情视图 -->
  <div v-if="visible && currentMedia" class="media-detail-modal" @click="close">
    <!-- 导航按钮 -->
    <button class="nav-btn nav-btn-left" @click.stop="navigate(-1)">
      <svg viewBox="0 0 24 24" width="24" height="24" fill="currentColor">
        <path d="M15.41 7.41L14 6l-6 6 6 6 1.41-1.41L10.83 12z"/>
      </svg>
    </button>
    <button class="nav-btn nav-btn-right" @click.stop="navigate(1)">
      <svg viewBox="0 0 24 24" width="24" height="24" fill="currentColor">
        <path d="M10 6L8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z"/>
      </svg>
    </button>
    
    <div class="media-detail" @click.stop>
      <div class="media-detail-header">
        <div class="media-position">
          {{ currentIndex + 1 }} / {{ photos.length }}
        </div>
        <button class="close-btn" @click="close">
          <svg viewBox="0 0 24 24" width="24" height="24" fill="currentColor">
            <path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"/>
          </svg>
        </button>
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
  z-index: 3000;
  animation: fadeIn 0.2s ease;
  transition: opacity 0.2s ease;
}

.media-detail {
  width: 95%;
  height: 95%;
  background-color: #121212;
  border-radius: 16px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  animation: slideIn 0.2s ease;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
}

.media-detail-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1.5rem 2rem;
  background-color: rgba(255, 255, 255, 0.05);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  position: relative;
  z-index: 10;
}

.media-position {
  color: white;
  font-size: 1rem;
  font-weight: 600;
  background-color: rgba(255, 255, 255, 0.1);
  padding: 0.5rem 1.2rem;
  border-radius: 25px;
  backdrop-filter: blur(5px);
  transition: all 0.3s ease;
}

.media-position:hover {
  background-color: rgba(255, 255, 255, 0.15);
  transform: scale(1.02);
}

.media-detail-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.media-image-container {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2rem;
  background-color: #0a0a0a;
  overflow: hidden;
  position: relative;
  transition: all 0.3s ease;
}

.media-image-container::before {
  content: '';
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.03) 0%, rgba(255, 255, 255, 0.01) 100%);
  pointer-events: none;
}

.media-image {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
  border-radius: 12px;
  box-shadow: 0 10px 40px rgba(0, 0, 0, 0.3);
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  cursor: zoom-in;
}

.media-image:hover {
  transform: scale(1.02);
  box-shadow: 0 15px 50px rgba(0, 0, 0, 0.4);
}

.media-metadata {
  padding: 2rem;
  background-color: rgba(255, 255, 255, 0.03);
  backdrop-filter: blur(10px);
  border-top: 1px solid rgba(255, 255, 255, 0.1);
  transition: all 0.3s ease;
}

.media-metadata h3 {
  margin-bottom: 1.5rem;
  color: white;
  font-size: 1.3rem;
  font-weight: 600;
  letter-spacing: 0.5px;
  text-shadow: 0 2px 10px rgba(0, 0, 0, 0.3);
}

.metadata-info {
  display: flex;
  flex-wrap: wrap;
  gap: 2rem;
}

.metadata-item {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  background-color: rgba(255, 255, 255, 0.05);
  padding: 0.75rem 1.25rem;
  border-radius: 12px;
  backdrop-filter: blur(5px);
  transition: all 0.3s ease;
}

.metadata-item:hover {
  background-color: rgba(255, 255, 255, 0.08);
  transform: translateY(-2px);
  box-shadow: 0 5px 15px rgba(0, 0, 0, 0.2);
}

.metadata-item .label {
  color: #aaa;
  font-size: 0.875rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.metadata-item .value {
  color: white;
  font-size: 0.9rem;
  font-weight: 400;
}

/* 关闭按钮 */
.close-btn {
  width: 45px;
  height: 45px;
  background-color: rgba(255, 255, 255, 0.1);
  color: white;
  border: none;
  border-radius: 50%;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.3s ease;
  backdrop-filter: blur(5px);
}

.close-btn:hover {
  background-color: rgba(255, 255, 255, 0.2);
  transform: scale(1.1);
  box-shadow: 0 5px 15px rgba(0, 0, 0, 0.3);
}

.close-btn:active {
  transform: scale(0.95);
}

/* 导航按钮 */
.nav-btn {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  width: 60px;
  height: 60px;
  background-color: rgba(255, 255, 255, 0.1);
  color: white;
  border: none;
  border-radius: 50%;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.3s ease;
  backdrop-filter: blur(10px);
  z-index: 5;
  box-shadow: 0 5px 15px rgba(0, 0, 0, 0.3);
}

.nav-btn:hover {
  background-color: rgba(255, 255, 255, 0.2);
  transform: translateY(-50%) scale(1.1);
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.4);
}

.nav-btn:active {
  transform: translateY(-50%) scale(0.95);
}

.nav-btn-left {
  left: 2rem;
}

.nav-btn-right {
  right: 2rem;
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
    transform: translateY(30px) scale(0.95);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@keyframes pulse {
  0% {
    transform: scale(1);
  }
  50% {
    transform: scale(1.05);
  }
  100% {
    transform: scale(1);
  }
}

/* 响应式设计 */
@media (max-width: 768px) {
  .media-detail {
    width: 100%;
    height: 100%;
    border-radius: 0;
    box-shadow: none;
  }
  
  .media-detail-header {
    padding: 1.2rem 1.5rem;
  }
  
  .media-image-container {
    padding: 1rem;
  }
  
  .media-metadata {
    padding: 1.5rem;
  }
  
  .metadata-info {
    flex-direction: column;
    gap: 1rem;
  }
  
  .nav-btn {
    width: 50px;
    height: 50px;
  }
  
  .nav-btn-left {
    left: 1rem;
  }
  
  .nav-btn-right {
    right: 1rem;
  }
  
  .media-position {
    font-size: 0.9rem;
    padding: 0.4rem 1rem;
  }
  
  .close-btn {
    width: 40px;
    height: 40px;
  }
}

@media (max-width: 480px) {
  .media-metadata h3 {
    font-size: 1.1rem;
  }
  
  .metadata-item {
    padding: 0.6rem 1rem;
  }
  
  .metadata-item .label,
  .metadata-item .value {
    font-size: 0.8rem;
  }
}
</style>
