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
      @close="handleMediaDetailClose"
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
// 暂时注释掉 Tauri API 导入，测试白屏问题
// import { fs } from "@tauri-apps/plugin-fs";
// import { path } from "@tauri-apps/api";

// 组件引用
const cameraPreviewRef = ref(null);

// 状态管理
const latestPhoto = ref(null);
const showPhotoGallery = ref(false);
const photos = ref([]);
const showMediaDetail = ref(false);
const currentMediaIndex = ref(0);
const isMirror = ref(false);
const appDataPath = ref('');
const photosDataFile = ref('');

/**
 * 获取照片的显示URL
 * @param {string} photoUrl - 照片的原始URL或本地路径
 * @returns {string} 可在前端显示的URL
 */
function getPhotoDisplayUrl(photoUrl) {
  try {
    // 检查photoUrl是否有效
    if (!photoUrl) {
      console.error('Invalid photo URL:', photoUrl);
      return '';
    }
    
    // 检查是否已经是URL格式
    if (photoUrl.startsWith('http://') || photoUrl.startsWith('https://') || photoUrl.startsWith('file://')) {
      return photoUrl;
    }
    
    // 检查是否是本地文件路径
    if (photoUrl.includes('/') || photoUrl.includes('\\')) {
      // 在Tauri中，本地文件需要使用file://协议
      // 确保路径是绝对路径
      if (!photoUrl.startsWith('/')) {
        // 如果是相对路径，使用appDataPath作为基础
        if (appDataPath.value) {
          return 'file://' + appDataPath.value + '/' + photoUrl;
        } else {
          console.warn('App data path not initialized, using original URL');
          return photoUrl;
        }
      }
      return 'file://' + photoUrl;
    }
    
    // 否则返回原始URL
    return photoUrl;
  } catch (error) {
    console.error('Failed to get photo display URL:', error);
    return photoUrl;
  }
}

/**
 * 初始化应用数据路径
 */
async function initAppDataPath() {
  try {
    // 暂时返回空实现，测试白屏问题
    console.log('Skipping app data path initialization for testing');
  } catch (error) {
    console.error('Failed to initialize app data path:', error);
  }
}

/**
 * 加载保存的照片数据
 */
async function loadPhotosData() {
  try {
    // 暂时返回空实现，测试白屏问题
    console.log('Skipping photos data loading for testing');
  } catch (error) {
    console.error('Failed to load photos data:', error);
  }
}

/**
 * 保存照片数据到本地文件
 */
async function savePhotosData() {
  try {
    // 暂时返回空实现，测试白屏问题
    console.log('Skipping photos data saving for testing');
  } catch (error) {
    console.error('Failed to save photos data:', error);
  }
}

/**
 * 处理拍照事件
 * @param {string} photoUrl - 拍摄的照片URL
 */
async function handlePhotoTaken(photoUrl) {
  try {
    // 生成文件名
    const fileName = generateFileName('jpg');
    
    // 暂时使用原始URL，不保存到本地文件系统
    const savedFilePath = photoUrl;
    
    // 更新照片列表
    const newPhoto = {
      id: generateId(),
      url: savedFilePath, // 保存原始URL
      fileName,
      timestamp: new Date()
    };
    photos.value.unshift(newPhoto);
    latestPhoto.value = savedFilePath; // 直接使用原始URL
    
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
    
    // 暂时跳过持久化保存
    console.log('Skipping photo data persistence for testing');
  } catch (error) {
    console.error('Failed to handle photo taken:', error);
    // 即使处理失败，也不影响应用运行
  }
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
  // 不再隐藏相册页面，让详情页面直接叠加在相册页面之上
  // showPhotoGallery.value = false;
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

/**
 * 处理媒体详情关闭事件
 */
function handleMediaDetailClose() {
  // 直接隐藏详情页面，因为相册页面一直都在下面
  showMediaDetail.value = false;
}

// 生命周期函数
onMounted(async () => {
  try {
    // 初始化应用数据路径
    await initAppDataPath();
    // 加载保存的照片数据
    await loadPhotosData();
  } catch (error) {
    console.error('Failed to initialize app data:', error);
    // 即使初始化失败，应用也能正常启动
  }
  // 监听 ESC 键退出全屏或关闭模态框
  document.addEventListener('keydown', handleKeyDown);
});

onUnmounted(async () => {
  document.removeEventListener('keydown', handleKeyDown);
  // 应用关闭时保存照片数据
  try {
    if (photosDataFile.value) {
      await savePhotosData();
    }
  } catch (error) {
    console.error('Failed to save photos data on unmount:', error);
  }
});

/**
 * 处理键盘事件
 * @param {KeyboardEvent} e - 键盘事件对象
 */
function handleKeyDown(e) {
  // ESC 键关闭所有模态框
  if (e.key === 'Escape') {
    if (showMediaDetail.value) {
      handleMediaDetailClose();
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
