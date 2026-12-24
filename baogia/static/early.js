// Chạy trước khi vẽ trang để giá vốn không loé lên trước mặt khách.
try { if (localStorage.getItem('an-gia-von') === '1') document.documentElement.classList.add('an-gia-von'); } catch { /* trình duyệt chặn lưu trữ */ }
