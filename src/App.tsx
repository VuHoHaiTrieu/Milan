import "./App.css";
import { APP_NAME } from "./app/metadata";

function App() {
  return (
    <main className="app-shell">
      <aside className="sidebar" aria-label="Điều hướng chính">
        <div className="brand"><span className="brand-mark" aria-hidden="true">M</span><div><strong>{APP_NAME}</strong><span>Local-first device care</span></div></div>
        <nav>
          <a className="nav-item active" href="#overview" aria-current="page">Tổng quan</a>
          <a className="nav-item" href="#storage">Lưu trữ</a>
          <a className="nav-item" href="#resources">Tài nguyên</a>
          <a className="nav-item" href="#history">Lịch sử</a>
          <a className="nav-item" href="#settings">Cài đặt</a>
        </nav>
        <p className="privacy-note">Dữ liệu được xử lý cục bộ trên thiết bị.</p>
      </aside>
      <section className="content" id="overview" aria-labelledby="page-title">
        <header className="page-header"><div><p className="eyebrow">PHASE 0 · APP SHELL</p><h1 id="page-title">Chào mừng đến với {APP_NAME}</h1><p className="subtitle">Một nền tảng quản lý thiết bị minh bạch, riêng tư và local-first.</p></div><span className="status-badge"><span aria-hidden="true" /> Khung ứng dụng sẵn sàng</span></header>
        <section className="hero-card" aria-labelledby="ready-title"><div><span className="card-kicker">Sẵn sàng để phát triển</span><h2 id="ready-title">Milan đang ở nền tảng an toàn ban đầu</h2><p>App shell đã được thiết lập. Các tính năng đọc thông tin thiết bị sẽ được bổ sung ở Phase 1.</p></div><div className="shield" aria-hidden="true">✓</div></section>
        <section className="feature-grid" aria-label="Trạng thái tính năng">
          <article className="feature-card"><span className="feature-icon" aria-hidden="true">◌</span><h2>Chẩn đoán thiết bị</h2><p>Đang chờ Phase 1</p></article>
          <article className="feature-card"><span className="feature-icon" aria-hidden="true">▦</span><h2>Phân tích lưu trữ</h2><p>Đang chờ Phase 2</p></article>
          <article className="feature-card"><span className="feature-icon" aria-hidden="true">⌁</span><h2>Dọn dẹp an toàn</h2><p>Đang chờ Phase 3–4</p></article>
        </section>
        <footer className="content-footer">Milan · Windows-first · Không telemetry mặc định</footer>
      </section>
    </main>
  );
}

export default App;
