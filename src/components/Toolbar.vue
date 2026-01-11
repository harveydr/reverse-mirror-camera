<template>
  <!-- 底部工具栏 -->
  <div class="toolbar">
    <!-- 相册按钮 -->
    <button class="gallery-btn" @click="showPhotoGallery = true">
      <img v-if="latestPhoto" :src="latestPhoto" alt="最新照片" class="latest-photo-thumb" />
      <span v-else>相册</span>
    </button>
    
    <!-- 拍摄按钮 -->
    <button class="capture-btn" @click="onCapture">
      <div class="capture-inner">
            <!-- 相机图标 -->
            <svg class="camera-icon" viewBox="0 0 1024 1024" version="1.1" xmlns="http://www.w3.org/2000/svg">
              <path d="M813.812907 828.826855l-31.770588 0 0 0L241.960751 828.826855l-0.004093 0-31.766494 0c-35.092239 0-63.541175-28.369118-63.541175-63.365166L146.648988 337.743234c0-34.996049 28.448936-63.365166 63.541175-63.365166l31.766494 0 0.004093 0 0 0 103.249549 0 39.709397-63.365166c0-8.749268 22.99983-15.84078 31.774681-15.84078l190.614315 0c8.769734 0 31.770588 7.091512 31.770588 15.84078l39.712467 63.365166 103.250572 0 31.770588 0c35.092239 0 63.537082 28.369118 63.537082 63.365166l0 427.718455C877.349989 800.457738 848.905146 828.826855 813.812907 828.826855L813.812907 828.826855zM512.001023 337.743234c-114.046453 0-206.504214 92.201935-206.504214 205.940372 0 113.739461 92.457762 205.936279 206.504214 205.936279 114.043383 0 206.496028-92.196819 206.500121-205.928093l0-0.016373C718.497051 429.941076 626.044406 337.743234 512.001023 337.743234L512.001023 337.743234zM512.001023 686.254719c-78.958306 0-142.963039-63.828724-142.963039-142.571113 0-78.738295 64.004733-142.571113 142.963039-142.571113 78.955236 0 142.963039 63.832817 142.963039 142.571113C654.964062 622.425995 590.95626 686.254719 512.001023 686.254719L512.001023 686.254719zM512.001023 686.254719" fill="#272636" p-id="6542"></path>
            </svg>
          </div>
    </button>
    
    <!-- 镜像切换按钮 -->
    <button class="mirror-btn" @click="onMirrorToggle" :class="{ 'active': isMirror }">
      <svg t="1765872242194" class="mirror-icon" viewBox="0 0 1024 1024" version="1.1" xmlns="http://www.w3.org/2000/svg" p-id="5537">
        <path d="M443.221333 279.893333a21.632 21.632 0 0 0 1.28 0.426667L223.573333 211.2a37.034667 37.034667 0 0 0-44.672 36.266667v528.981333a37.034667 37.034667 0 0 0 44.672 36.352l226.517334-70.741333c14.933333-7.68 25.088-23.253333 25.088-41.088V323.84a46.421333 46.421333 0 0 0-31.914667-43.989333z m-23.68 404.906667l-185.088 49.322667V289.792l185.088 49.322667v345.685333z m388.693334-474.325333c-2.688 0-5.205333 0.298667-7.68 0.725333l-218.368 68.352c0.341333-0.085333 0.597333-0.085333 0.768-0.170667a46.336 46.336 0 0 0-34.005334 44.586667v376.917333c0 17.92 10.197333 33.408 25.088 41.173334l226.346667 70.741333a37.034667 37.034667 0 0 0 44.757333-36.352V247.466667a36.778667 36.778667 0 0 0-36.949333-36.992z" fill="#ffffffff" p-id="5538"></path>
      </svg>
    </button>
  </div>
</template>

<script setup>
import { ref, watch } from "vue";

// 定义属性
const props = defineProps({
  latestPhoto: {
    type: String,
    default: null
  },
  isMirror: {
    type: Boolean,
    default: false
  }
});

// 定义事件
const emit = defineEmits(['capture', 'mirror-toggle', 'show-gallery']);

// 状态
const showPhotoGallery = ref(false);

/**
 * 拍摄按钮点击事件
 */
function onCapture() {
  emit('capture');
}

/**
 * 镜像切换按钮点击事件
 */
function onMirrorToggle() {
  emit('mirror-toggle');
}

// 监听showPhotoGallery变化，向外发送事件
watch(() => showPhotoGallery.value, (newVal) => {
  if (newVal) {
    emit('show-gallery');
  }
});
</script>

<style scoped>
/* 底部工具栏 */
.toolbar {
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 3rem; /* 增大图标间距 */
  padding: 1.5rem;
  background-color: transparent;
  z-index: 10;
}

/* 相册按钮 */
.gallery-btn {
  position: relative;
  width: 50px;
  height: 50px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-radius: 50%;
  background-color: rgba(255, 255, 255, 0.1);
  cursor: pointer;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
}

.gallery-btn:hover {
  border-color: rgba(255, 255, 255, 0.6);
  background-color: rgba(255, 255, 255, 0.2);
}

/* 最新照片缩略图 */
.latest-photo-thumb {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  object-fit: cover;
}

/* 拍摄按钮 */
.capture-btn {
  width: 80px;
  height: 80px;
  border: 3px solid white;
  border-radius: 50%;
  background-color: transparent;
  cursor: pointer;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  justify-content: center;
  position: relative;
}

.capture-btn:hover {
  transform: scale(1.05);
}

.capture-btn:active {
  transform: scale(0.95);
}

.capture-inner {
  width: 60px;
  height: 60px;
  background-color: white;
  border-radius: 50%;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  justify-content: center;
}

/* 相机图标样式 */
.camera-icon {
  width: 30px;
  height: 30px;
  fill: #272636;
}

/* 镜像切换按钮 */
.mirror-btn {
  width: 50px;
  height: 50px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-radius: 50%;
  background-color: rgba(255, 255, 255, 0.1);
  cursor: pointer;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  justify-content: center;
  position: relative;
}

.mirror-btn:hover {
  border-color: rgba(255, 255, 255, 0.6);
  background-color: rgba(255, 255, 255, 0.2);
}

.mirror-btn.active {
  border-color: rgba(255, 255, 255, 0.8);
  background-color: rgba(255, 255, 255, 0.3);
}

/* 镜像图标 */
.mirror-icon {
  width: 24px;
  height: 24px;
  transition: transform 0.2s ease;
}

/* 激活状态下的镜像图标 */
.mirror-btn.active .mirror-icon {
  transform: scaleX(-1);
}

/* 响应式设计 */
@media (max-width: 768px) {
  .toolbar {
    gap: 2rem;
    padding: 1rem;
  }
  
  .capture-btn {
    width: 70px;
    height: 70px;
  }
  
  .capture-inner {
    width: 50px;
    height: 50px;
  }
  
  .gallery-btn,
  .mirror-btn {
    width: 45px;
    height: 45px;
    padding: 0.5rem;
  }
}
</style>
