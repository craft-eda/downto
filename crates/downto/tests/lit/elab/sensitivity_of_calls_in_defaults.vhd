-- The default of a parameter has to be static (LRM 6.5.2), so a call of an
-- impure function there is an error, which is a warning unless in strict mode
-- (DT0902). A call in it counts for the subprogram that has the parameter
-- (4.3), whether a call of that one needs the default or not, so the set of
-- `all` has what the function reads (11.3).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK:   left_out: process
-- CHECK-NEXT:     sensitivity all: a, b
-- CHECK:   given: process
-- CHECK-NEXT:     sensitivity all: c, a, b
-- CHECK:   own: process
-- CHECK-NEXT:     sensitivity all: a, b
-- CHECK:   never_called: process
-- CHECK-NEXT:     sensitivity all: c
-- CHECK-NOT: sensitivity
-- CHECK: warning[DT0902]
-- FILE: t.vhd
entity e is
  port (a, b, c : in bit);
end entity;
architecture x of e is
  impure function f return bit is begin return a and b; end function;
  procedure def (y, z : in bit := f) is begin null; end procedure;
begin
  left_out : process (all) begin def; end process;
  given : process (all) begin def(c); end process;
  own : process (all)
    procedure p (z : in bit := f) is begin null; end procedure;
  begin
    p;
  end process;
  never_called : process (all)
    procedure p (z : in bit := f) is begin null; end procedure;
  begin
    assert c = '1';
  end process;
end architecture;
