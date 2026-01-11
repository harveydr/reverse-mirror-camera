<template>
  <div class="app-container">
    <!-- 摄像头预览组件 -->
    <CameraPreview 
      ref="cameraPreviewRef"
      @photo-taken="handlePhotoTaken"
    />
            
    <!-- 底部工具栏组件 -->
    <Toolbar 
      :latest-photo="latestPhoto"
      :is-mirror="isMirror"
      @capture="handleCapture"
      @mirror-toggle="handleMirrorToggle"
      @show-gallery="showPhotoGallery = true"
    />
    
    <!-- 照片相册组件 -->
    <PhotoGallery 
      :photos="photos"
      :visible="showPhotoGallery"
      @close="showPhotoGallery = false"
      @photo-click="handlePhotoClick"
    />
    
    <!-- 媒体详情组件 -->
    <MediaDetail 
      :photos="photos"
      :current-index="currentMediaIndex"
      :visible="showMediaDetail"
      @close="showMediaDetail = false"
      @navigate="handleMediaNavigate"
    />
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from "vue";
import CameraPreview from "./components/CameraPreview.vue";
import Toolbar from "./components/Toolbar.vue";
import PhotoGallery from "./components/PhotoGallery.vue";
import MediaDetail from "./components/MediaDetail.vue";
import { generateId, generateFileName } from "./utils/index.js";

// 组件引用
const cameraPreviewRef = ref(null);

// 状态管理
const latestPhoto = ref(null);
const showPhotoGallery = ref(false);
const photos = ref([]);
const showMediaDetail = ref(false);
const currentMediaIndex = ref(0);
const isMirror = ref(false);

/**
 * 处理拍照事件
 * @param {string} photoUrl - 拍摄的照片URL
 */
function handlePhotoTaken(photoUrl) {
  // 生成文件名
  const fileName = generateFileName('jpg');
  
  // 更新照片列表
  const newPhoto = {
    id: generateId(),
    url: photoUrl,
    fileName,
    timestamp: new Date()
  };
  photos.value.unshift(newPhoto);
  latestPhoto.value = photoUrl;
  
  // 调试信息
  console.log('New photo added:', newPhoto);
  console.log('Photos array length:', photos.value.length);
  
  // 保存到本地（使用浏览器默认下载功能）
  const link = document.createElement('a');
  link.href = photoUrl;
  link.download = fileName;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
}

/**
 * 处理拍摄按钮点击事件
 */
function handleCapture() {
  if (cameraPreviewRef.value) {
    cameraPreviewRef.value.takePhoto();
  }
}

/**
 * 处理镜像切换按钮点击事件
 */
function handleMirrorToggle() {
  if (cameraPreviewRef.value) {
    cameraPreviewRef.value.toggleMirror();
    isMirror.value = !isMirror.value;
  }
}

/**
 * 处理照片点击事件
 * @param {number} index - 照片索引
 */
function handlePhotoClick(index) {
  currentMediaIndex.value = index;
  showMediaDetail.value = true;
  showPhotoGallery.value = false;
}

/**
 * 处理媒体导航事件
 * @param {number} direction - 导航方向，-1表示上一个，1表示下一个
 */
function handleMediaNavigate(direction) {
  // 计算新的索引
  let newIndex = currentMediaIndex.value + direction;
  
  // 边界处理：循环切换
  if (newIndex < 0) {
    newIndex = photos.value.length - 1;
  } else if (newIndex >= photos.value.length) {
    newIndex = 0;
  }
  
  // 更新当前媒体索引
  currentMediaIndex.value = newIndex;
}

// 生命周期函数
onMounted(() => {
  // 监听 ESC 键退出全屏或关闭模态框
  document.addEventListener('keydown', handleKeyDown);
});

onUnmounted(() => {
  document.removeEventListener('keydown', handleKeyDown);
});

/**
 * 处理键盘事件
 * @param {KeyboardEvent} e - 键盘事件对象
 */
function handleKeyDown(e) {
  // ESC 键关闭所有模态框
  if (e.key === 'Escape') {
    if (showMediaDetail.value) {
      showMediaDetail.value = false;
    } else if (showPhotoGallery.value) {
      showPhotoGallery.value = false;
    }
  }
  
  // 空格键拍照
  if (e.key === ' ' && cameraPreviewRef.value?.isCameraActive) {
    e.preventDefault();
    handleCapture();
  }
  
  // 左右方向键切换媒体
  if (showMediaDetail.value) {
    if (e.key === 'ArrowLeft') {
      e.preventDefault();
      handleMediaNavigate(-1); // 上一个
    } else if (e.key === 'ArrowRight') {
      e.preventDefault();
      handleMediaNavigate(1); // 下一个
    }
  }
}
</script>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
  background-color: #000;
  color: #fff;
  overflow: hidden;
}

.app-container {
  width: 100vw;
  height: 100vh;
  position: relative;
  overflow: hidden;
  background-color: #000;
}
</style>
