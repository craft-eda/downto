-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 3: character = std.standard.character enumeration (256 literals)
-- CHECK-NEXT: type 4: std.standard.string array (type 2 range 1 to 5) of type 3
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: process on list i at
-- CHECK-NEXT: variable y : type 0 at
-- CHECK-NEXT: call subprogram 0(i, y)
-- CHECK-NEXT: o <= subprogram 1(y) : type 0
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).f[std.standard.integer, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : variable out type 0 at
-- CHECK-NEXT: foreign "lib f"
-- CHECK-NEXT: subprogram 1: function work.top(rtl).f[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: return value (x + 1) : type 1

-- FILE: t.vhd
entity top is
  port (i : in integer; o : out integer);
end entity;
architecture rtl of top is
  function f(x : integer) return integer is
  begin
    return x + 1;
  end function;
  procedure f(x : in integer; y : out integer) is
  begin
    y := x;
  end procedure;
  attribute foreign of f : procedure is "lib f";
begin
  process (i)
    variable y : integer;
  begin
    f(i, y);
    o <= f(y);
  end process;
end architecture;
