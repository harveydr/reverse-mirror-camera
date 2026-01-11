<template>
  <div class="camera-container" :class="{ 'mirror': isMirror, 'taking-photo': isTakingPhoto }">
    <video ref="videoRef" autoplay playsinline></video>
    <canvas ref="canvasRef" style="display: none;"></canvas>
    
    <!-- 权限提示 -->
    <div v-if="cameraPermissionDenied" class="permission-denied">
      <h2>摄像头权限被拒绝</h2>
      <p>请在系统设置中允许应用访问摄像头</p>
      <button @click="startCamera">重试</button>
    </div>
    
    <!-- 无摄像头提示 -->
    <div v-else-if="cameras.length === 0 && !isCameraActive" class="no-camera">
      <h2>未检测到摄像头</h2>
      <p>请连接摄像头后重试</p>
      <button @click="startCamera">重试</button>
    </div>
    
    <!-- 摄像头控制信息 -->
    <div class="camera-info">
      <span>{{ cameras[0]?.label || '摄像头' }}</span>
      <span>{{ isMirror ? '镜像模式' : '正常模式' }}</span>
    </div>
    
    <!-- 全屏按钮 -->
    <button class="fullscreen-btn" @click="toggleFullscreen">
      {{ isFullscreen ? '退出全屏' : '全屏' }}
    </button>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from "vue";

// 定义事件
const emit = defineEmits(['photo-taken']);

// 状态管理
const videoRef = ref(null);
const canvasRef = ref(null);
const isCameraActive = ref(false);
const isMirror = ref(false);
const cameraPermissionDenied = ref(false);
const cameras = ref([]);
const isTakingPhoto = ref(false);
const isFullscreen = ref(false);

/**
 * 获取可用摄像头列表
 */
async function getCameras() {
  try {
    // 请求摄像头权限
    await navigator.mediaDevices.getUserMedia({ video: true });
    
    const devices = await navigator.mediaDevices.enumerateDevices();
    cameras.value = devices.filter(device => device.kind === 'videoinput');
    console.log('Detected cameras:', cameras.value);
  } catch (error) {
    console.error('Error getting cameras:', error);
    if (error.name === 'NotAllowedError') {
      cameraPermissionDenied.value = true;
    } else {
      console.error('Camera detection failed:', error);
    }
  }
}

/**
 * 启动摄像头
 */
async function startCamera() {
  try {
    await getCameras();
    
    if (cameras.value.length === 0) {
      console.error('No cameras found');
      return;
    }

    // 使用更简单的约束来提高兼容性
    const constraints = {
      video: {
        deviceId: cameras.value[0]?.deviceId || undefined,
        width: { ideal: 1280 },
        height: { ideal: 720 },
        frameRate: { ideal: 30 }
      }
    };

    const stream = await navigator.mediaDevices.getUserMedia(constraints);
    if (videoRef.value) {
      videoRef.value.srcObject = stream;
      isCameraActive.value = true;
      cameraPermissionDenied.value = false;
      console.log('Camera started successfully with stream:', stream);
    }
  } catch (error) {
    console.error('Error starting camera:', error);
    if (error.name === 'NotAllowedError') {
      cameraPermissionDenied.value = true;
    } else if (error.name === 'NotFoundError') {
      console.error('Camera not found error:', error);
    } else {
      console.error('Unknown camera error:', error);
    }
  }
}

/**
 * 停止摄像头
 */
function stopCamera() {
  if (videoRef.value && videoRef.value.srcObject) {
    const stream = videoRef.value.srcObject;
    const tracks = stream.getTracks();
    tracks.forEach(track => track.stop());
    videoRef.value.srcObject = null;
    isCameraActive.value = false;
  }
}

/**
 * 切换镜像模式
 */
function toggleMirror() {
  isMirror.value = !isMirror.value;
}

/**
 * 切换全屏模式
 */
function toggleFullscreen() {
  if (!isFullscreen.value) {
    document.documentElement.requestFullscreen();
    isFullscreen.value = true;
  } else {
    document.exitFullscreen();
    isFullscreen.value = false;
  }
}

/**
 * 拍照功能
 */
async function takePhoto() {
  if (!isCameraActive.value || !videoRef.value || !canvasRef.value) return;
  
  // 拍照反馈
  isTakingPhoto.value = true;
  setTimeout(() => {
    isTakingPhoto.value = false;
  }, 200);
  
  const canvas = canvasRef.value;
  const context = canvas.getContext('2d');
  
  // 设置画布大小
  canvas.width = videoRef.value.videoWidth;
  canvas.height = videoRef.value.videoHeight;
  
  // 绘制画面（考虑镜像）
  if (isMirror.value) {
    context.save();
    context.translate(canvas.width, 0);
    context.scale(-1, 1);
    context.drawImage(videoRef.value, 0, 0, canvas.width, canvas.height);
    context.restore();
  } else {
    context.drawImage(videoRef.value, 0, 0, canvas.width, canvas.height);
  }
  
  // 转换为 base64 字符串
  const photoUrl = canvas.toDataURL('image/jpeg', 0.9);
  
  // 发送拍照事件
  emit('photo-taken', photoUrl);
}

// 生命周期函数
onMounted(() => {
  startCamera();
  
  // 监听全屏变化
  document.addEventListener('fullscreenchange', () => {
    isFullscreen.value = !!document.fullscreenElement;
  });
});

onUnmounted(() => {
  stopCamera();
});

// 暴露方法给父组件
defineExpose({
  takePhoto,
  toggleMirror,
  toggleFullscreen,
  get isCameraActive() {
    return isCameraActive.value;
  }
});
</script>

<style scoped>
/* 摄像头预览区域 */
.camera-container {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
}

.camera-container video {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  transition: transform 0.1s ease;
  z-index: 1;
}

.camera-container.mirror video {
  transform: scaleX(-1);
}

.camera-container.taking-photo video {
  filter: brightness(1.5);
}

/* 权限和无摄像头提示 */
.permission-denied,
.no-camera {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  text-align: center;
  padding: 2rem;
  background-color: rgba(0, 0, 0, 0.8);
  border-radius: 12px;
  max-width: 400px;
}

.permission-denied h2,
.no-camera h2 {
  margin-bottom: 1rem;
  font-size: 1.5rem;
}

.permission-denied p,
.no-camera p {
  margin-bottom: 1.5rem;
  color: #ccc;
}

.permission-denied button,
.no-camera button {
  padding: 0.75rem 1.5rem;
  background-color: #4CAF50;
  color: white;
  border: none;
  border-radius: 8px;
  font-size: 1rem;
  cursor: pointer;
  transition: background-color 0.2s;
}

.permission-denied button:hover,
.no-camera button:hover {
  background-color: #45a049;
}

/* 摄像头信息 */
.camera-info {
  position: absolute;
  top: 1rem;
  left: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  background-color: rgba(0, 0, 0, 0.6);
  padding: 0.75rem;
  border-radius: 8px;
  font-size: 0.875rem;
  color: #fff;
}

/* 全屏按钮 */
.fullscreen-btn {
  position: absolute;
  top: 1rem;
  right: 1rem;
  padding: 0.5rem 1rem;
  background-color: rgba(0, 0, 0, 0.6);
  color: white;
  border: 1px solid rgba(255, 255, 255, 0.3);
  border-radius: 8px;
  font-size: 0.875rem;
  cursor: pointer;
  transition: all 0.2s;
}

.fullscreen-btn:hover {
  background-color: rgba(0, 0, 0, 0.8);
  border-color: rgba(255, 255, 255, 0.5);
}
</style>
