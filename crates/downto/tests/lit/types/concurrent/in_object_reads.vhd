-- A port of mode in as the actual of a signal parameter of mode in (LRM
-- 6.5.2, 4.2.2.3). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; o : out bit);
end;
architecture a of e is
  procedure copy (signal x : in bit; signal y : out bit) is
  begin
    y <= x;
  end procedure;
begin
  -- A port of mode in for a signal parameter of mode in.
  copy(i, o);
end;
