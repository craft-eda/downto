-- The arguments of a call are in the order of the parameters: named ones in
-- their place, and the default of one that is open or left out (DS-10, LRM
-- 4.2.2.1, 6.5.7.1, 9.3.4). The value of an argument that no subtype depends on
-- does not make another callee, but another index range does. The parameters
-- have their class and mode (LRM 4.2.2.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 8: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 3, unresolved at
-- CHECK-NEXT: constant base : type 0 = 10 at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: signal t : type 0, unresolved at
-- CHECK-NEXT: signal u : type 0, unresolved at
-- CHECK-NEXT: signal b : type 2, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: s <= ((subprogram 0(i, 20, false) + subprogram 0(i, 20, true)) + subprogram 0(i, 20, true)) : type 4
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: t <= (subprogram 1(i, 10) + subprogram 1(i, 1)) : type 4
-- CHECK-NEXT: process in block 0: assignment on v(3 downto 0), i, v at
-- CHECK-NEXT: b <= (subprogram 2(v(3 downto 0), i) xor subprogram 3(v, (i + 1))) : type 7
-- CHECK-NEXT: process in block 0: process on list i at
-- CHECK-NEXT: variable q : type 0 at
-- CHECK-NEXT: variable r : type 0 at
-- CHECK-NEXT: variable n : type 1 = 0 at
-- CHECK-NEXT: call subprogram 4(i, 3, q, r, n)
-- CHECK-NEXT: call subprogram 4(q, 7, r, q, n)
-- CHECK-NEXT: u <= ((q + r) + n) : type 4
-- CHECK-NEXT: subprogram 0: function work.top(rtl).scale[std.standard.integer, std.standard.integer, std.standard.boolean return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter by : constant in type 0 at
-- CHECK-NEXT: parameter neg : constant in type 8 at
-- CHECK-NEXT: if neg
-- CHECK-NEXT: return value (- (x * by)) : type 4
-- CHECK-NEXT: return value (x * by) : type 4
-- CHECK-NEXT: subprogram 1: impure function work.top(rtl).offset[std.standard.integer, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter o : constant in type 0 at
-- CHECK-NEXT: return value ((x + o) + s) : type 4
-- CHECK-NEXT: subprogram 2: function work.top(rtl).bit_at[std.standard.bit_vector, std.standard.integer return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 6 at
-- CHECK-NEXT: parameter at : constant in type 1 at
-- CHECK-NEXT: return value x(at)
-- CHECK-NEXT: subprogram 3: function work.top(rtl).bit_at[std.standard.bit_vector, std.standard.integer return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 3 at
-- CHECK-NEXT: parameter at : constant in type 1 at
-- CHECK-NEXT: return value x(at)
-- CHECK-NEXT: subprogram 4: procedure work.top(rtl).divide[std.standard.integer, std.standard.integer, std.standard.integer, std.standard.integer, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: parameter q : variable out type 0 at
-- CHECK-NEXT: parameter r : variable out type 0 at
-- CHECK-NEXT: parameter count : variable inout type 1 at
-- CHECK-NEXT: q := (a / b) : type 4
-- CHECK-NEXT: r := (a rem b) : type 4
-- CHECK-NEXT: count := (count + 1) : type 4
-- FILE: t.vhd
entity top is
  port (i : in integer; v : in bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  constant base : integer := 10;
  signal s, t, u : integer;
  signal b : bit;
  function scale(x : integer; by : integer := base * 2; neg : boolean := false) return integer is
  begin
    if neg then
      return -x * by;
    end if;
    return x * by;
  end function;
  impure function offset(x : integer; o : integer := base) return integer is
  begin
    return x + o + s;
  end function;
  function bit_at(x : bit_vector; at : natural) return bit is
  begin
    return x(at);
  end function;
  procedure divide(a, b : in integer; variable q, r : out integer; variable count : inout natural) is
  begin
    q := a / b;
    r := a rem b;
    count := count + 1;
  end procedure;
begin
  s <= scale(i) + scale(neg => true, x => i) + scale(i, open, true);
  t <= offset(i) + offset(o => 1, x => i);
  b <= bit_at(v(3 downto 0), i) xor bit_at(at => i + 1, x => v);
  process (i)
    variable q, r : integer;
    variable n : natural := 0;
  begin
    divide(i, 3, q, r, n);
    divide(count => n, r => q, q => r, b => 7, a => q);
    u <= q + r + n;
  end process;
end architecture;
