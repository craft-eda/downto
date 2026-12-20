-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.pt : protected
-- CHECK-NEXT: procedure work.p.pt.inc : []
-- CHECK-NEXT: type work.p.f : file of work.p.pt
-- CHECK-NEXT: implicit file_open [work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.f]
-- CHECK-NEXT: implicit read [work.p.f, work.p.pt]
-- CHECK-NEXT: implicit write [work.p.f, work.p.pt]
-- CHECK-NEXT: implicit flush [work.p.f]
-- CHECK-NEXT: implicit endfile [work.p.f return std.standard.boolean]
-- CHECK-NEXT: t.vhd:92..94: error[DT0308]: a file type cannot hold values of protected type pt
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pt is protected
    procedure inc;
  end protected;
  type f is file of pt;
end;
