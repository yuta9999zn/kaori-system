---
code: MSG
title: "Thông báo dùng chung"
doc_type: spec
section: 5
order: 60
---
Mỗi thông báo hiển thị cho người dùng được định nghĩa một lần ở đây và được nhắc tới bằng mã. Giao diện dịch thông báo theo mã lỗi của backend (xem [[page:ERR-LOG]] mục 3 và 7). Nguồn: `docs/source/data/messages.json`.

## Lỗi hệ thống

{{macro:messages type=System}}

## Lỗi của người dùng

{{macro:messages type=User}}

## Xác nhận

{{macro:messages type=Confirm}}

## Thành công

{{macro:messages type=Success}}

## Thông tin

{{macro:messages type=Info}}

## Cảnh báo

{{macro:messages type=Warning}}
