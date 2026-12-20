-- A variable must have a fully constrained subtype (LRM 6.4.2.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: variable work.e(a).process#1.text : std.standard.string
-- CHECK-NEXT: t.vhd:76..82: error[DT0311]: a variable must have a fully constrained subtype, and string is not fully constrained here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    variable text : string;
  begin
    wait;
  end process;
end;
