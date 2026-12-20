-- A file declaration needs a file type (LRM 6.4.2.5).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: file work.e(a).process#1.f : std.standard.integer
-- CHECK-NEXT: t.vhd:69..76: error[DT0311]: a file object must be of a file type, and integer is an integer type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    file f : integer;
  begin
    wait;
  end process;
end;
