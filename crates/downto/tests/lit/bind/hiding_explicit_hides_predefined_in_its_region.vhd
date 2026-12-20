-- In one declarative region an explicit declaration hides the predefined
-- operation it is a homograph of (LRM 12.3): the explicit MINIMUM of t is a
-- candidate in the package body and the predefined MINIMUM of t is not. The
-- predefined MINIMUM operations of STD.STANDARD have other profiles and
-- stay visible. NVC 1.23.1 and GHDL 6.1.0 both analyse this design.
-- RUN: downto bind --candidates p.vhd | FileCheck %s
-- CHECK: 234..241 minimum -> overloaded(16)
-- CHECK-NEXT: std.standard.minimum(bit)@implicit
-- CHECK-NEXT: std.standard.minimum(bit_vector)@implicit
-- CHECK-NEXT: std.standard.minimum(boolean)@implicit
-- CHECK-NEXT: std.standard.minimum(boolean_vector)@implicit
-- CHECK-NEXT: std.standard.minimum(character)@implicit
-- CHECK-NEXT: std.standard.minimum(file_open_kind)@implicit
-- CHECK-NEXT: std.standard.minimum(file_open_status)@implicit
-- CHECK-NEXT: std.standard.minimum(integer)@implicit
-- CHECK-NEXT: std.standard.minimum(integer_vector)@implicit
-- CHECK-NEXT: std.standard.minimum(real)@implicit
-- CHECK-NEXT: std.standard.minimum(real_vector)@implicit
-- CHECK-NEXT: std.standard.minimum(severity_level)@implicit
-- CHECK-NEXT: std.standard.minimum(string)@implicit
-- CHECK-NEXT: std.standard.minimum(time)@implicit
-- CHECK-NEXT: std.standard.minimum(time_vector)@implicit
-- CHECK-NEXT: work.p.minimum@function
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type t is range 0 to 9;
  function minimum (a, b : t) return t;
end package;
package body p is
  function minimum (a, b : t) return t is
  begin
    return a;
  end function;
  function g return t is
  begin
    return minimum(1, 2);
  end function;
end package body;
