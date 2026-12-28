-- Each block of a for generate statement reports the values outside the subtypes of its own
-- subprograms, and no other (LRM 5.2.1, 11.8, 14.5.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT: g(1): for generate
-- CHECK-NEXT: constant i : integer = 1
-- CHECK-NEXT: constant c_argument : ?
-- CHECK-NEXT: constant c_result : ?
-- CHECK-NEXT: g(2): for generate
-- CHECK-NEXT: constant i : integer = 2
-- CHECK-NEXT: constant c_argument : integer = 2
-- CHECK-NEXT: constant c_result : integer = 2
-- CHECK-NEXT: g(3): for generate
-- CHECK-NEXT: constant i : integer = 3
-- CHECK-NEXT: constant c_argument : integer = 2
-- CHECK-NEXT: constant c_result : integer = 1
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0400]: value 2 is outside the range 0 to 1 of s (in instance :top:g(1))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0400]: value 3 is outside the range 0 to 1 of s, in the call of result (in instance :top:g(1))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: evaluation stopped here
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  g : for i in 1 to 3 generate
    subtype s is integer range 0 to i;
    function argument(x : s) return integer is
    begin
      return x;
    end function;
    function result(x : integer) return s is
    begin
      return x;
    end function;
    constant c_argument : integer := argument(2);
    constant c_result : integer := result(4 - i);
  begin
  end generate;
end architecture;
