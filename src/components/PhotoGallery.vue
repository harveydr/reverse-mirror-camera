<template>
  <!-- 照片预览模态框 -->
  <div v-if="visible" class="photo-gallery-modal" @click="close">
    <div class="photo-gallery" @click.stop>
      <div class="gallery-header">
        <h2>照片相册</h2>
        <button class="close-btn" @click="close">×</button>
      </div>
      <div class="gallery-content">
        <div v-if="photos.length === 0" class="no-photos">
          <p>暂无照片</p>
        </div>
        <div v-else class="photo-grid">
        <div 
          v-for="(photo, index) in photos" 
          :key="photo.id" 
          class="photo-item"
          @click="onPhotoClick(index)"
        >
          <img :src="photo.url" :alt="photo.fileName" />
          
          <div class="photo-info">
            <span>{{ photo.fileName }}</span>
          </div>
        </div>
      </div>
      </div>
    </div>
  </div>
</template>

<script setup>

// 定义属性
const props = defineProps({
  photos: {
    type: Array,
    default: () => []
  },
  visible: {
    type: Boolean,
    default: false
  }
});

// 定义事件
const emit = defineEmits(['close', 'photo-click']);

/**
 * 关闭相册
 */
function close() {
  emit('close');
}

/**
 * 点击照片事件
 * @param {number} index - 照片索引
 */
function onPhotoClick(index) {
  emit('photo-click', index);
}
</script>

<style scoped>
/* 照片相册模态框 */
.photo-gallery-modal {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  background-color: rgba(0, 0, 0, 0.9);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  animation: fadeIn 0.15s ease;
  transition: opacity 0.15s ease;
}

.photo-gallery {
  width: 90%;
  height: 90%;
  background-color: #1a1a1a;
  border-radius: 12px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.gallery-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1.5rem;
  background-color: #2a2a2a;
  border-bottom: 1px solid #3a3a3a;
}

.gallery-header h2 {
  font-size: 1.5rem;
  color: #fff;
}

.close-btn {
  width: 40px;
  height: 40px;
  background-color: transparent;
  color: #fff;
  border: none;
  font-size: 2rem;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  transition: background-color 0.2s;
}

.close-btn:hover {
  background-color: #3a3a3a;
}

.gallery-content {
  flex: 1;
  overflow-y: auto;
  padding: 1.5rem;
}

.no-photos {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: #666;
  font-size: 1.125rem;
}

.photo-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  grid-auto-rows: 200px;
  gap: 1rem;
}

.photo-item {
  position: relative;
  border-radius: 8px;
  overflow: hidden;
  cursor: pointer;
  width: 100%;
  height: 100%;
  transition: transform 0.2s;
}

.photo-item:hover {
  transform: scale(1.02);
}

.photo-item img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.photo-info {
  position: absolute;
  bottom: 0;
  left: 0;
  right: 0;
  background: linear-gradient(transparent, rgba(0, 0, 0, 0.8));
  padding: 1rem 0.75rem 0.75rem;
  font-size: 0.75rem;
  color: #fff;
  opacity: 0;
  transition: opacity 0.2s;
}

.photo-item:hover .photo-info {
  opacity: 1;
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

/* 响应式设计 */
@media (max-width: 768px) {
  .photo-gallery {
    width: 100%;
    height: 100%;
    border-radius: 0;
  }
  
  .photo-grid {
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    grid-auto-rows: 120px;
    gap: 0.5rem;
  }
  
  .gallery-content {
    padding: 1rem;
  }
}
</style>
