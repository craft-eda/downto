-- A subprogram actual whose parameters differ from the formal's in
-- class or mode does not conform (LRM 4.10, 6.5.6.2): p takes a signal
-- where the formal takes a variable, q2 a constant where it takes a
-- signal, r has mode out where it has inout, and fs.q takes a variable.
-- NVC 1.23.1 and GHDL 6.1.0 accept all four.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 607..608 p : error
-- CHECK-NEXT: 615..617 q2 : error
-- CHECK-NEXT: 666..667 r : error
-- CHECK-NEXT: 674..675 q : error
-- CHECK-NEXT: t.vhd:607..608: error[DT0350]: no visible subprogram p has a profile conforming to generic p (LRM 6.5.6.2, 4.10)
-- CHECK-NEXT: t.vhd:615..617: error[DT0350]: no visible subprogram q2 has a profile conforming to generic q (LRM 6.5.6.2, 4.10)
-- CHECK-NEXT: t.vhd:666..667: error[DT0350]: no visible subprogram r has a profile conforming to generic p (LRM 6.5.6.2, 4.10)
-- CHECK-NEXT: t.vhd:674..675: error[DT0350]: no visible subprogram q has a profile conforming to generic q (LRM 6.5.6.2, 4.10)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (
    procedure p(x : inout integer);
    procedure q(signal s : in bit)
  );
end package;
package fs is
  procedure p(signal x : inout integer);
  procedure q(variable s : in bit);
  procedure r(x : out integer);
  procedure q2(constant s : in bit);
end package;
package body fs is
  procedure p(signal x : inout integer) is begin end;
  procedure q(variable s : in bit) is begin end;
  procedure r(x : out integer) is begin x := 0; end;
  procedure q2(constant s : in bit) is begin end;
end package body;
use work.fs.all;
package u is
  package b1 is new work.gp generic map (p => p, q => q2);
  package b2 is new work.gp generic map (p => r, q => q);
end package;
