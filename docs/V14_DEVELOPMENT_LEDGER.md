# Sổ phát triển V14

| Checkpoint | Kết quả quan sát và quyết định |
| --- | --- |
| V13 đối chứng `58c3dad` | Hai Qwen thực hiện cùng 5 ca. Phép tính cho kết quả sai ở cả hai. 4B vướng guard ở lượt nhắc nhãn. D đặt cache và profile thử, C sát 0 byte. |
| V14 `453202d` | Auto định tuyến chỉ đọc, Wikipedia Windows, bản sao hội thoại local, contract streaming và corpus. Bản dev thông thường hết 48 giây tại nhiều lượt nạp 1.5B. Build cùng source với tối ưu `sha2`/`digest` xác nhận 1.5B chạy lại mà giữ check hash. Prompt thử chưa cải thiện ca toán và VI. |
| V14 `3658a9f` | WebView nghiệm thu hỗn hợp, đọc thật và search. Ghim tối ưu hash vào dev profile. Giữ system prompt V13. Benchmark thấy 4B thiếu commit trong lượt này. Ảnh thật phát hiện nút nhảy che phần gợi ý ở phiên trống. |
| V14 `8820c1c` | Sửa gợi ý và nút nhảy. Nghiệm thu lại ảnh 320/390/1366, RAM thật + model thật, Wikipedia và archive xuyên hai tiến trình. Chạy lại đủ 12 lượt hai model, xác nhận hạn chế toán và VI. Cả hai job qua trên đúng SHA. [CI #190](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50104052337) |

Gate hiện hành gồm gói phát hành cục bộ, thiết bị Android thật, quyền nghiệm thu VM cho installer và Computer Use, bộ held-out độc lập và ngân sách ứng viên model. [Tài nguyên](AI_TECHNICAL_AUDIT.md) · [Trạng thái](PROJECT_STATUS.md) · [Runtime](RUNTIME_ACCEPTANCE.md)
