-- A declaration made potentially visible by a use clause is not made
-- directly visible within the immediate scope of a homograph (LRM 12.4 a).
-- The MINIMUM of t, declared in the architecture, is such a homograph of the
-- imported constant, so the constant is not a candidate; the predefined
-- MINIMUM operations of STD.STANDARD, of other profiles, stay visible.
-- NVC 1.23.1 and GHDL 6.1.0 both analyse this design.
-- RUN: downto bind --candidates e.vhd | FileCheck %s
-- CHECK: 172..179 minimum -> overloaded(16)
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
-- CHECK-NEXT: work.e(a).minimum(t)@implicit
-- CHECK-NEXT: 180..181 t -> work.e(a).t@type
-- CHECK-NOT: work.p1.minimum
-- FILE: e.vhd
package p1 is
  constant minimum : integer := 0;
end package;
use work.p1.all;
entity e is
end entity;
architecture a of e is
  type t is range 0 to 9;
  constant x : t := minimum(t'(1), t'(2));
begin
end architecture;
