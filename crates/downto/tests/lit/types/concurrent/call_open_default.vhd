-- open for a parameter with a default, positional and named: the default
-- gives the actual (LRM 9.3.4, 10.7). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s, t : bit;
  procedure pr (signal x : in bit; y : in bit := '0') is
  begin
  end procedure;
  function f (x : bit; y : bit := '0') return bit is
  begin
    return x;
  end function;
begin
  -- open for a parameter with a default takes the default.
  t <= f(s, open);
  t <= f(s, y => open);
  pr(s, open);
end;
