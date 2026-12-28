-- The subtypes of the parameters, results and objects of a subprogram that is declared
-- in a for generate statement are those of its own block (LRM 11.8, 14.5.3).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT: g(1): for generate
-- CHECK-NEXT: constant i : integer = 1
-- CHECK-NEXT: constant c_argument : integer = 1
-- CHECK-NEXT: constant c_default : integer = 1
-- CHECK-NEXT: constant c_result : integer = 1
-- CHECK-NEXT: constant c_local : integer = 1
-- CHECK-NEXT: constant c_nested : integer = 1
-- CHECK-NEXT: constant c_long : integer = 1
-- CHECK-NEXT: constant c_copied : integer = 1
-- CHECK-NEXT: inner(1): for generate
-- CHECK-NEXT: constant j : integer = 1
-- CHECK-NEXT: constant c : integer = 1
-- CHECK-NEXT: inner(2): for generate
-- CHECK-NEXT: constant j : integer = 2
-- CHECK-NEXT: constant c : integer = 2
-- CHECK-NEXT: g(2): for generate
-- CHECK-NEXT: constant i : integer = 2
-- CHECK-NEXT: constant c_argument : integer = 2
-- CHECK-NEXT: constant c_default : integer = 2
-- CHECK-NEXT: constant c_result : integer = 2
-- CHECK-NEXT: constant c_local : integer = 2
-- CHECK-NEXT: constant c_nested : integer = 2
-- CHECK-NEXT: constant c_long : integer = 2
-- CHECK-NEXT: constant c_copied : integer = 2
-- CHECK-NEXT: inner(1): for generate
-- CHECK-NEXT: constant j : integer = 1
-- CHECK-NEXT: constant c : integer = 2
-- CHECK-NEXT: inner(2): for generate
-- CHECK-NEXT: constant j : integer = 2
-- CHECK-NEXT: constant c : integer = 4
-- CHECK-NEXT: g(3): for generate
-- CHECK-NEXT: constant i : integer = 3
-- CHECK-NEXT: constant c_argument : integer = 3
-- CHECK-NEXT: constant c_default : integer = 3
-- CHECK-NEXT: constant c_result : integer = 3
-- CHECK-NEXT: constant c_local : integer = 3
-- CHECK-NEXT: constant c_nested : integer = 3
-- CHECK-NEXT: constant c_long : integer = 3
-- CHECK-NEXT: constant c_copied : integer = 3
-- CHECK-NEXT: inner(1): for generate
-- CHECK-NEXT: constant j : integer = 1
-- CHECK-NEXT: constant c : integer = 3
-- CHECK-NEXT: inner(2): for generate
-- CHECK-NEXT: constant j : integer = 2
-- CHECK-NEXT: constant c : integer = 6
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  g : for i in 1 to 3 generate
    subtype s is integer range 0 to i;
    subtype v is bit_vector(1 to i);
    function argument(x : s := i) return integer is
    begin
      return x;
    end function;
    function result(x : integer) return s is
    begin
      return x;
    end function;
    function local(x : integer) return integer is
      subtype t is integer range 0 to i;
      variable y : t := x;
    begin
      return y;
    end function;
    function nested(x : integer) return integer is
      function inner(z : s) return s is
      begin
        return z;
      end function;
    begin
      return inner(x);
    end function;
    function long(x : v) return natural is
    begin
      return x'length;
    end function;
    procedure copy(x : in s; y : out s) is
    begin
      y := x;
    end procedure;
    function copied(x : integer) return integer is
      variable y : integer;
    begin
      copy(x, y);
      return y;
    end function;
    constant c_argument : integer := argument(i);
    constant c_default : integer := argument;
    constant c_result : integer := result(i);
    constant c_local : integer := local(i);
    constant c_nested : integer := nested(i);
    constant c_long : integer := long((1 to i => '1'));
    constant c_copied : integer := copied(i);
  begin
    inner : for j in 1 to 2 generate
      subtype s2 is integer range 0 to i * j;
      function product(x : s2; y : s) return s2 is
      begin
        return x * y;
      end function;
      constant c : integer := product(j, i);
    begin
    end generate;
  end generate;
end architecture;
