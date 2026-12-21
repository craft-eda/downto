-- The implicit signals 'STABLE, 'QUIET, 'TRANSACTION and 'DELAYED of a
-- signal parameter of any mode and of any type, a generic type too, are
-- not read within a subprogram (LRM 4.2.2.3), and the parameter is
-- visible nowhere else. NVC 1.23.1 rejects each; GHDL 6.1.0 rejects
-- 'STABLE, 'TRANSACTION and 'DELAYED.
-- signal_parameter_attributes.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:143..151: error[DT0330]: attribute 'stable of a signal parameter cannot be read in its subprogram (LRM 4.2.2.3)
-- CHECK-NEXT: t.vhd:168..178: error[DT0330]: attribute 'quiet of a signal parameter cannot be read in its subprogram (LRM 4.2.2.3)
-- CHECK-NEXT: t.vhd:192..205: error[DT0330]: attribute 'transaction of a signal parameter cannot be read in its subprogram (LRM 4.2.2.3)
-- CHECK-NEXT: t.vhd:290..299: error[DT0330]: attribute 'delayed of a signal parameter cannot be read in its subprogram (LRM 4.2.2.3)
-- CHECK-NEXT: t.vhd:530..538: error[DT0330]: attribute 'stable of a signal parameter cannot be read in its subprogram (LRM 4.2.2.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity st is
end entity;
architecture a of st is
  procedure p(signal x : in bit_vector(0 to 1)) is
    variable b : boolean;
  begin
    b := x'stable(1 ns);
    b := x(0)'quiet;
    wait on x'transaction;
  end procedure;
  function f(signal x : bit) return boolean is
  begin
    return x'delayed(1 ns) = '1';
  end function;
begin
end architecture;
package gp is
  generic (type t);
  procedure pg(signal s : in t);
end package;
package body gp is
  procedure pg(signal s : in t) is
    variable b : boolean;
  begin
    b := s'stable;
  end procedure;
end package body;
