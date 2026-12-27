-- A subprogram decorated with FOREIGN has the value of the attribute in place
-- of statements, whether it has a body or not (DS-10, LRM 20.1). A signature
-- tells which overload the attribute is of (LRM 4.5.3, 7.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: real = std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 4: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 5: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 4 range 2 downto 0) of type 5
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port r : in type 1, unresolved at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: signal t : type 0, unresolved at
-- CHECK-NEXT: signal u : type 1, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: s <= subprogram 0(i, 1) : type 0
-- CHECK-NEXT: process in block 0: assignment on r at
-- CHECK-NEXT: u <= subprogram 1(r, 1.0) : type 1
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: t <= subprogram 2(i, i) : type 0
-- CHECK-NEXT: process in block 0: process on list i at
-- CHECK-NEXT: variable v : type 6 at
-- CHECK-NEXT: call subprogram 3(i, v)
-- CHECK-NEXT: subprogram 0: function work.some.add[std.standard.integer, std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: foreign "VHPIDIRECT add_int"
-- CHECK-NEXT: subprogram 1: function work.some.add[std.standard.real, std.standard.real return std.standard.real] return type 1 at
-- CHECK-NEXT: parameter a : constant in type 1 at
-- CHECK-NEXT: parameter b : constant in type 1 at
-- CHECK-NEXT: return value (a + b) : type 3
-- CHECK-NEXT: subprogram 2: function work.c_side.add[std.standard.integer, std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: foreign "VHPIDIRECT whole"
-- CHECK-NEXT: subprogram 3: procedure work.some.trace[std.standard.integer, std.standard.bit_vector] at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : variable out type 6 at
-- CHECK-NEXT: foreign "VHPIDIRECT trace"
-- FILE: t.vhd
package c_side is
  function add(a, b : integer) return integer;
  attribute foreign of all : function is "VHPIDIRECT whole";
end package;
package some is
  function add(a, b : integer) return integer;
  function add(a, b : real) return real;
  attribute foreign of add [integer, integer return integer] : function is "VHPIDIRECT add_int";
  procedure trace(x : in integer; variable y : out bit_vector);
  attribute foreign of trace : procedure is "VHPIDIRECT trace";
end package;
package body some is
  function add(a, b : integer) return integer is
  begin
    return 0;
  end function;
  function add(a, b : real) return real is
  begin
    return a + b;
  end function;
  procedure trace(x : in integer; variable y : out bit_vector) is
  begin
  end procedure;
end package body;
use work.some.all;
entity top is
  port (i : in integer; r : in real);
end entity;
architecture rtl of top is
  signal s, t : integer;
  signal u : real;
begin
  s <= add(i, 1);
  u <= add(r, 1.0);
  t <= work.c_side.add(i, i);
  process (i)
    variable v : bit_vector(2 downto 0);
  begin
    trace(i, v);
  end process;
end architecture;
