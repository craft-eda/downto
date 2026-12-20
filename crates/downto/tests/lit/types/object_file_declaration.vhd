-- A file declaration has a file subtype (LRM 6.4.2.5).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: file work.e(a).process#1.f : std.textio.text
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
entity e is end;
architecture a of e is
begin
  process
    file f : text;
  begin
    wait;
  end process;
end;
