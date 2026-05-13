<template>
  <div class="app">
    <h1 class="title">系统资源监控</h1>
    
    <div class="metrics-cards">
      <div class="card">
        <h3>CPU 使用率</h3>
        <div class="value">{{ metrics.cpu_usage.toFixed(1) }}%</div>
      </div>
      <div class="card">
        <h3>内存使用</h3>
        <div class="value">{{ metrics.memory_percentage.toFixed(1) }}%</div>
        <div class="sub-value">{{ formatBytes(metrics.memory_used) }} / {{ formatBytes(metrics.memory_total) }}</div>
      </div>
      <div class="card">
        <h3>网络上传</h3>
        <div class="value">{{ formatSpeed(metrics.network_upload) }}</div>
      </div>
      <div class="card">
        <h3>网络下载</h3>
        <div class="value">{{ formatSpeed(metrics.network_download) }}</div>
      </div>
    </div>

    <div class="charts">
      <div class="chart-container">
        <h3>CPU 使用率</h3>
        <canvas ref="cpuChart"></canvas>
      </div>
      <div class="chart-container">
        <h3>内存使用率</h3>
        <canvas ref="memoryChart"></canvas>
      </div>
      <div class="chart-container">
        <h3>网络速度</h3>
        <canvas ref="networkChart"></canvas>
      </div>
    </div>

    <div class="process-table-container">
      <h3>CPU 占用最高的前 10 个进程</h3>
      <table class="process-table">
        <thead>
          <tr>
            <th>排名</th>
            <th>进程名称</th>
            <th>PID</th>
            <th>CPU 占用率</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(process, index) in metrics.top_processes" :key="process.pid">
            <td>{{ index + 1 }}</td>
            <td>{{ process.name }}</td>
            <td>{{ process.pid }}</td>
            <td :class="getCpuClass(process.cpu_usage)">{{ process.cpu_usage.toFixed(1) }}%</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { Chart, registerables } from 'chart.js'
import { listen } from '@tauri-apps/api/event'

Chart.register(...registerables)

const metrics = ref({
  cpu_usage: 0,
  memory_used: 0,
  memory_total: 0,
  memory_percentage: 0,
  network_upload: 0,
  network_download: 0,
  top_processes: []
})

const cpuChart = ref(null)
const memoryChart = ref(null)
const networkChart = ref(null)

let cpuChartInstance = null
let memoryChartInstance = null
let networkChartInstance = null

const maxDataPoints = 60
const cpuData = ref([])
const memoryData = ref([])
const uploadData = ref([])
const downloadData = ref([])
const labels = ref([])

let unlisten = null
let labelCounter = 0

const formatBytes = (bytes) => {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

const formatSpeed = (bytesPerSecond) => {
  if (bytesPerSecond === 0) return '0 B/s'
  const k = 1024
  const sizes = ['B/s', 'KB/s', 'MB/s', 'GB/s']
  const i = Math.floor(Math.log(bytesPerSecond) / Math.log(k))
  return parseFloat((bytesPerSecond / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

const getCpuClass = (usage) => {
  if (usage > 70) return 'cpu-high'
  if (usage > 30) return 'cpu-medium'
  return 'cpu-low'
}

const createCharts = () => {
  const commonOptions = {
    responsive: true,
    maintainAspectRatio: false,
    animation: {
      duration: 300
    },
    scales: {
      x: {
        grid: {
          color: 'rgba(255, 255, 255, 0.1)'
        },
        ticks: {
          color: 'rgba(255, 255, 255, 0.7)'
        }
      },
      y: {
        beginAtZero: true,
        max: 100,
        grid: {
          color: 'rgba(255, 255, 255, 0.1)'
        },
        ticks: {
          color: 'rgba(255, 255, 255, 0.7)',
          callback: (value) => value + '%'
        }
      }
    },
    plugins: {
      legend: {
        display: false
      }
    }
  }

  cpuChartInstance = new Chart(cpuChart.value, {
    type: 'line',
    data: {
      labels: labels.value,
      datasets: [{
        data: cpuData.value,
        borderColor: '#00d4ff',
        backgroundColor: 'rgba(0, 212, 255, 0.1)',
        fill: true,
        tension: 0.4,
        borderWidth: 2
      }]
    },
    options: commonOptions
  })

  memoryChartInstance = new Chart(memoryChart.value, {
    type: 'line',
    data: {
      labels: labels.value,
      datasets: [{
        data: memoryData.value,
        borderColor: '#ff6b6b',
        backgroundColor: 'rgba(255, 107, 107, 0.1)',
        fill: true,
        tension: 0.4,
        borderWidth: 2
      }]
    },
    options: commonOptions
  })

  const networkOptions = {
    ...commonOptions,
    scales: {
      ...commonOptions.scales,
      y: {
        beginAtZero: true,
        grid: {
          color: 'rgba(255, 255, 255, 0.1)'
        },
        ticks: {
          color: 'rgba(255, 255, 255, 0.7)',
          callback: (value) => formatSpeed(value)
        }
      }
    },
    plugins: {
      legend: {
        display: true,
        labels: {
          color: 'rgba(255, 255, 255, 0.7)'
        }
      }
    }
  }

  networkChartInstance = new Chart(networkChart.value, {
    type: 'line',
    data: {
      labels: labels.value,
      datasets: [
        {
          label: '上传',
          data: uploadData.value,
          borderColor: '#4ecdc4',
          backgroundColor: 'rgba(78, 205, 196, 0.1)',
          fill: true,
          tension: 0.4,
          borderWidth: 2
        },
        {
          label: '下载',
          data: downloadData.value,
          borderColor: '#ffe66d',
          backgroundColor: 'rgba(255, 230, 109, 0.1)',
          fill: true,
          tension: 0.4,
          borderWidth: 2
        }
      ]
    },
    options: networkOptions
  })
}

const updateCharts = () => {
  if (cpuChartInstance) {
    cpuChartInstance.data.labels = labels.value
    cpuChartInstance.data.datasets[0].data = cpuData.value
    cpuChartInstance.update('none')
  }
  
  if (memoryChartInstance) {
    memoryChartInstance.data.labels = labels.value
    memoryChartInstance.data.datasets[0].data = memoryData.value
    memoryChartInstance.update('none')
  }
  
  if (networkChartInstance) {
    networkChartInstance.data.labels = labels.value
    networkChartInstance.data.datasets[0].data = uploadData.value
    networkChartInstance.data.datasets[1].data = downloadData.value
    networkChartInstance.update('none')
  }
}

onMounted(async () => {
  createCharts()
  
  unlisten = await listen('system-metrics', (event) => {
    metrics.value = event.payload
    
    labelCounter++
    labels.value.push(labelCounter.toString())
    cpuData.value.push(metrics.value.cpu_usage)
    memoryData.value.push(metrics.value.memory_percentage)
    uploadData.value.push(metrics.value.network_upload)
    downloadData.value.push(metrics.value.network_download)
    
    if (labels.value.length > maxDataPoints) {
      labels.value.shift()
      cpuData.value.shift()
      memoryData.value.shift()
      uploadData.value.shift()
      downloadData.value.shift()
    }
    
    updateCharts()
  })
})

onUnmounted(() => {
  if (unlisten) {
    unlisten()
  }
  if (cpuChartInstance) cpuChartInstance.destroy()
  if (memoryChartInstance) memoryChartInstance.destroy()
  if (networkChartInstance) networkChartInstance.destroy()
})
</script>

<style scoped>
.app {
  max-width: 1400px;
  margin: 0 auto;
}

.title {
  text-align: center;
  font-size: 2rem;
  margin-bottom: 30px;
  color: #ffffff;
  text-shadow: 0 0 10px rgba(0, 212, 255, 0.5);
}

.metrics-cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 20px;
  margin-bottom: 30px;
}

.card {
  background: linear-gradient(135deg, #16213e 0%, #1a1a2e 100%);
  border-radius: 12px;
  padding: 20px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  text-align: center;
}

.card h3 {
  font-size: 1rem;
  color: rgba(255, 255, 255, 0.7);
  margin-bottom: 10px;
}

.card .value {
  font-size: 2rem;
  font-weight: bold;
  color: #00d4ff;
}

.card .sub-value {
  font-size: 0.85rem;
  color: rgba(255, 255, 255, 0.5);
  margin-top: 5px;
}

.charts {
  display: grid;
  grid-template-columns: 1fr;
  gap: 30px;
}

.chart-container {
  background: linear-gradient(135deg, #16213e 0%, #1a1a2e 100%);
  border-radius: 12px;
  padding: 20px;
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.chart-container h3 {
  font-size: 1.2rem;
  color: rgba(255, 255, 255, 0.9);
  margin-bottom: 20px;
  text-align: center;
}

.chart-container canvas {
  height: 250px !important;
}

.process-table-container {
  background: linear-gradient(135deg, #16213e 0%, #1a1a2e 100%);
  border-radius: 12px;
  padding: 20px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  margin-top: 30px;
}

.process-table-container h3 {
  font-size: 1.2rem;
  color: rgba(255, 255, 255, 0.9);
  margin-bottom: 20px;
  text-align: center;
}

.process-table {
  width: 100%;
  border-collapse: collapse;
}

.process-table th,
.process-table td {
  padding: 12px 16px;
  text-align: left;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.process-table th {
  font-weight: bold;
  color: rgba(255, 255, 255, 0.9);
  background: rgba(0, 212, 255, 0.1);
}

.process-table tbody tr:hover {
  background: rgba(255, 255, 255, 0.05);
}

.process-table td {
  color: rgba(255, 255, 255, 0.8);
}

.cpu-high {
  color: #ff6b6b !important;
  font-weight: bold;
}

.cpu-medium {
  color: #ffe66d !important;
}

.cpu-low {
  color: #4ecdc4 !important;
}
</style>
