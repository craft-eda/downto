-- Programs on which NVC 1.23.1 and GHDL 6.1.0 disagree, in what they accept
-- or in the value they print. Typing defers the expression or makes the
-- choice decision 0016 records, except in the cases marked LRM: there the
-- clauses named require an error, and typing diagnoses it.

-- CASE: d01 candidates that convert different operands: a relation argument left universal against one converted through a user "="
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d01 nvc=i=2 ghdl=(rejected)
-- DEFERRED: f((1 + 2 = 3), 4)
-- DEFERRED: 1 + 2 = 3
-- DEFERRED: 1 + 2
-- DEFERRED: 4
entity d01 is end;
architecture t of d01 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : my_int) return integer is begin return 1; end;
  function f (a : integer; b : integer) return integer is begin return 2; end;
begin
  process
    variable i : integer;
  begin
    i := f((1 + 2 = 3), 4);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d02 candidates that convert different operands, with the relation of two literals
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d02 nvc=i=2 ghdl=(rejected)
-- DEFERRED: f(1 = 3, 4)
-- DEFERRED: 1 = 3
-- DEFERRED: 4
entity d02 is end;
architecture t of d02 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : my_int) return integer is begin return 1; end;
  function f (a : integer; b : integer) return integer is begin return 2; end;
begin
  process
    variable i : integer;
  begin
    i := f(1 = 3, 4);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d03 the one legal call leaves a relation argument universal that another candidate converts; NVC takes the legal one, GHDL reports the call ambiguous
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d03 nvc=i=1 ghdl=(rejected)
-- DEFERRED: f(1 + 2 = 3)
-- DEFERRED: 1 + 2 = 3
entity d03 is end;
architecture t of d03 is
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean) return integer is begin return 1; end;
  function f (a : integer) return integer is begin return 2; end;
begin
  process
    variable i : integer;
  begin
    i := f(1 + 2 = 3);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d04 the one legal call leaves a relation argument universal that another candidate converts; NVC takes the other, GHDL reports the call ambiguous
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d04 nvc=i=2 ghdl=(rejected)
-- DEFERRED: f(1 + 2 = 3, 4)
-- DEFERRED: 1 + 2 = 3
-- DEFERRED: 4
entity d04 is end;
architecture t of d04 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : my_int) return integer is begin return 1; end;
  function f (a : integer; b : my_int) return integer is begin return 2; end;
begin
  process
    variable i : integer;
  begin
    i := f(1 + 2 = 3, 4);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d05 an imported unary "-" in the bounds of a discrete range and in a relation
-- TOOLS: accept
-- RUN: d05 nvc=left=42 c=42 b=false ghdl=left=-2 c=42 b=true
-- UNDECIDED: -2 to 2 => std.standard.integer range
-- UNDECIDED: -2 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer] of universal_integer
-- UNDECIDED: -1 @1 => std.standard.integer via work.d05p."-"
-- UNDECIDED: -1 @2 => universal_integer via implicit "-" [universal_integer] of universal_integer
-- UNDECIDED: -1 < 0 => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
package d05p is
  function "-" (r : integer) return integer;
end package;
package body d05p is
  function "-" (r : integer) return integer is begin return 42; end;
end package body;
use work.d05p.all;
entity d05 is end;
architecture t of d05 is
  type arr is array (-2 to 2) of integer;
  constant c : integer := -1;
  constant b : boolean := -1 < 0;
begin
  process begin
    report "left=" & integer'image(arr'left) & " c=" & integer'image(c) & " b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: d06 a universal case selector and a choice with an imported INTEGER "+"
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d06 nvc=two ghdl=(rejected)
-- UNDECIDED: 2 => universal_integer
-- UNDECIDED: 1 + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
package d06p is
  function "+" (l, r : integer) return integer;
end package;
package body d06p is
  function "+" (l, r : integer) return integer is begin return 42; end;
end package body;
use work.d06p.all;
entity d06 is end;
architecture t of d06 is
begin
  process begin
    case 2 is
      when 1 + 1 => report "two";
      when others => report "other";
    end case;
    wait;
  end process;
end;

-- CASE: d07 a relation between a function overloaded on its result type and a literal of two enumeration types
-- TOOLS: nvc=reject ghdl=accept
-- RUN: d07 nvc=(rejected) ghdl=b=true
-- UNDECIDED: f = green => std.standard.boolean via implicit "=" [work.d07(t).color, work.d07(t).color] of work.d07(t).color
-- UNDECIDED: f => work.d07(t).color via work.d07(t).f[1]
-- UNDECIDED: green @2 => work.d07(t).color via work.d07(t).green[1]
entity d07 is end;
architecture t of d07 is
  type color is (red, green, blue);
  type light is (red, amber, green);
  function f return color is begin return green; end;
  function f return integer is begin return 3; end;
begin
  process
    variable b : boolean;
  begin
    b := f = green; report "b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: d08 three candidates, one converting the relation argument: NVC calls it, GHDL reports the call ambiguous
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d08 nvc=i=4 ghdl=(rejected)
-- DEFERRED: f((1 + 2 = 3), 4)
-- DEFERRED: 4 @2
entity d08 is end;
architecture t of d08 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : integer) return integer is begin return 1; end;
  function f (a : boolean; b : my_int) return integer is begin return 2; end;
  function f (a : integer; b : boolean) return integer is begin return 3; end;
  function f (a : integer; b : integer) return integer is begin return 4; end;
begin
  process
    variable i : integer;
  begin
    i := f((1 + 2 = 3), 4);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d09 a disputed call defers its whole complete context: the operator above it, the relation around it and the target's value
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d09 nvc=i=3 b=false ghdl=(rejected)
-- DEFERRED: f((1 + 2 = 3), 4) + 1
-- DEFERRED: f((1 + 2 = 3), 4) @1
-- DEFERRED: 1 @3
-- DEFERRED: i < f((1 + 2 = 3), 4)
-- DEFERRED: i @2
-- DEFERRED: f((1 + 2 = 3), 4) @2
entity d09 is end;
architecture t of d09 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : my_int) return integer is begin return 1; end;
  function f (a : integer; b : integer) return integer is begin return 2; end;
begin
  process
    variable i : integer;
    variable b : boolean;
  begin
    i := f((1 + 2 = 3), 4) + 1;
    b := i < f((1 + 2 = 3), 4);
    report "i=" & integer'image(i) & " b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: d10 an attribute value against INTEGER and a user integer type: NVC converts it to INTEGER only, GHDL to both
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d10 nvc=i=1 ghdl=(rejected)
-- DEFERRED: f(s'length)
-- DEFERRED: s'length @1
-- DEFERRED: f(s'length + 1)
-- DEFERRED: s'length + 1
entity d10 is end;
architecture t of d10 is
  type my_int is range 0 to 100;
  signal s : bit_vector(0 to 7);
  function f (x : integer) return integer is begin return 1; end;
  function f (x : my_int) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f(s'length);
    i := f(s'length + 1);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d11 imported INTEGER "+", "-" and "**" in the bounds of discrete ranges of universal bounds
-- TOOLS: accept
-- RUN: d11 nvc=a1=5:5 a2=3 a3=4 a4=4 n=5 ghdl=a1=2:6 a2=4 a3=9 a4=7 n=6
-- UNDECIDED: 1 + 1 to 3 + 3 @1 => std.standard.integer range
-- UNDECIDED: 1 + 1 @1 => std.standard.integer (from universal_integer) via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 3 + 3 @1 => std.standard.integer (from universal_integer) via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 2 ** 2 => std.standard.integer (from universal_integer) via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- UNDECIDED: 10 - 1 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: s'length - 1 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 + 1 @2 => std.standard.integer (from universal_integer) via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 3 + 3 @2 => std.standard.integer (from universal_integer) via implicit "+" [universal_integer, universal_integer] of universal_integer
package d11p is
  function "+" (l, r : integer) return integer;
  function "-" (l, r : integer) return integer;
  function "**" (l, r : integer) return integer;
end package;
package body d11p is
  function "+" (l, r : integer) return integer is begin return 5; end;
  function "-" (l, r : integer) return integer is begin return 4; end;
  function "**" (l, r : integer) return integer is begin return 3; end;
end package body;
use work.d11p.all;
entity d11 is end;
architecture t of d11 is
  signal s : bit_vector(0 to 7);
  type a1 is array (1 + 1 to 3 + 3) of bit;
  type a2 is array (2 ** 2 to 9) of bit;
  type a3 is array (0 to 10 - 1) of bit;
  type a4 is array (0 to s'length - 1) of bit;
begin
  process
    variable n : integer := 0;
  begin
    for k in 1 + 1 to 3 + 3 loop n := k; end loop;
    report "a1=" & integer'image(a1'left) & ":" & integer'image(a1'right) & " a2=" & integer'image(a2'left) & " a3=" & integer'image(a3'right) & " a4=" & integer'image(a4'right) & " n=" & integer'image(n);
    wait;
  end process;
end;

-- CASE: d12 one candidate fits, and NVC resolves the relation argument for another that does not
-- TOOLS: nvc=reject ghdl=accept
-- RUN: d12 nvc=(rejected) ghdl=i=1
-- UNDECIDED: f((1 + 2 = 3), 4) => std.standard.integer via work.d12(t).f[1]
-- UNDECIDED: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
entity d12 is end;
architecture t of d12 is
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : integer) return integer is begin return 1; end;
  function f (a : integer; b : boolean) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f((1 + 2 = 3), 4);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d13 a user "+" returning INTEGER makes the first argument fit two candidates, converted to different types
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d13 nvc=i=2 ghdl=(rejected)
-- DEFERRED: f((1 + 2), (1 < 2))
-- DEFERRED: 1 + 2
-- DEFERRED: 1 < 2
entity d13 is end;
architecture t of d13 is
  type my_int is range 0 to 100;
  function "+" (l, r : integer) return integer is begin return 8; end;
  function f (a : integer; b : boolean) return integer is begin return 2; end;
  function f (a : my_int; b : boolean) return integer is begin return 3; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f((1 + 2), (1 < 2));
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d14 the one call that converts nothing is not what NVC takes: it resolves the relations through the user "<"
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d14 nvc=i=3 ghdl=(rejected)
-- DEFERRED: f((1 < 2), (1 + 2 < 4), true)
-- DEFERRED: 1 < 2
-- DEFERRED: 1 + 2 < 4
entity d14 is end;
architecture t of d14 is
  type my_int is range 0 to 100;
  function "<" (l, r : integer) return my_int is begin return 7; end;
  function f (a : integer; b : boolean; c : boolean) return integer is begin return 1; end;
  function f (a : boolean; b : boolean; c : boolean) return integer is begin return 2; end;
  function f (a : my_int; b : my_int; c : boolean) return integer is begin return 3; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f((1 < 2), (1 + 2 < 4), true);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d15 the characters of a string literal are not visible as literals of its element type, and only as CHARACTER literals otherwise
-- TOOLS: nvc=accept ghdl=reject
-- UNDECIDED: "ab" => work.d15p.ea
package d15p is
  type e is ('a', 'b');
  type ea is array (natural range <>) of e;
end;
use work.d15p.ea;
entity d15 is end;
architecture t of d15 is
  constant c : ea := "ab";
begin
end;

-- CASE: d16 std_logic_vector characters that are only CHARACTER literals otherwise, with std_logic_1164 not used
-- TOOLS: nvc=accept ghdl=reject
-- UNDECIDED: "ZX" => ieee.std_logic_1164.std_ulogic_vector
library ieee;
entity d16 is end;
architecture t of d16 is
  constant c : ieee.std_logic_1164.std_logic_vector(1 downto 0) := "ZX";
begin
end;

-- CASE: d17 a physical quotient in a loop bound with an attribute bound: NVC rejects the range, GHDL takes it as INTEGER
-- TOOLS: nvc=reject ghdl=accept
-- RUN: d17 nvc=(rejected) ghdl=i=11
-- UNDECIDED: v'length to e'pos(eb) + (k / u) => std.standard.integer range
entity d17 is end;
architecture t of d17 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    for q in v'length to e'pos(eb) + (k / u) loop i := q; end loop;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d18 a choice of a user integer type for an attribute value as the selector
-- TOOLS: nvc=reject ghdl=accept
-- RUN: d18 nvc=(rejected) ghdl=i=1
-- DEFERRED: my_int(4)
entity d18 is end;
architecture t of d18 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    case v'length is when my_int(4) => i := 1; when others => i := 2; end case;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d19 a selector that negates an attribute value with a declared "-" visible
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d19 nvc=i=2 ghdl=(rejected)
-- DEFERRED: -v'length
-- DEFERRED: v'high
entity d19 is end;
architecture t of d19 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
  function "-" (x : integer) return integer is begin return x; end;
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    case -v'length is when v'high => i := 1; when others => i := 2; end case;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d20 an INTEGER choice of a literal as the selector
-- TOOLS: nvc=reject ghdl=accept
-- RUN: d20 nvc=(rejected) ghdl=i=1
-- UNDECIDED: integer'(4) => std.standard.integer qualified
entity d20 is end;
architecture t of d20 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    case 4 is when integer'(4) => i := 1; when others => i := 2; end case;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: d21 an attribute value as the left operand of "mod" in an overloaded call
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d21 nvc=i=1 ghdl=(rejected)
-- DEFERRED: f(v'length mod 3)
entity d21 is end;
architecture t of d21 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
  function f (a : integer) return integer is begin return 1; end;
  function f (a : my_int) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    i := f(v'length mod 3);
    report "i=" & integer'image(i);
    wait;
  end process;
end;


-- CASE: lr1 a declared unary "-" returning a user integer type, applied to an INTEGER constant, against the predefined "-", both fitting the call
-- TOOLS: nvc=accept ghdl=reject
-- LRM: 12.3, 12.4, 12.5
-- RUN: lr1 nvc=i=2 ghdl=(rejected)
-- ERROR: DT0305 f(-ci)
entity lr1 is end;
architecture t of lr1 is
  type my_int is range 0 to 100;
  constant ci : integer := 4;
  function "-" (x : integer) return my_int is begin return 5; end;
  function f (a : integer) return integer is begin return 1; end;
  function f (a : my_int) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f(-ci);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: lr2 a declared binary "-" returning a user integer type, applied to INTEGER constants, in a relation
-- TOOLS: nvc=accept ghdl=reject
-- LRM: 9.2.3, 9.3.6, 12.3, 12.4, 12.5
-- RUN: lr2 nvc=b=true ghdl=(rejected)
-- ERROR: DT0305 ci - ci < 1
entity lr2 is end;
architecture t of lr2 is
  type my_int is range 0 to 100;
  constant ci : integer := 4;
  function "-" (l, r : integer) return my_int is begin return 0; end;
begin
  process
    variable b : boolean;
  begin
    b := ci - ci < 1;
    report "b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: lr3 a declared "abs" returning a user integer type, applied to an INTEGER constant, in a relation
-- TOOLS: nvc=accept ghdl=reject
-- LRM: 9.2.3, 9.3.6, 12.3, 12.4, 12.5
-- RUN: lr3 nvc=b=false ghdl=(rejected)
-- ERROR: DT0305 abs ci < 1
entity lr3 is end;
architecture t of lr3 is
  type my_int is range 0 to 100;
  constant ci : integer := 4;
  function "abs" (x : integer) return my_int is begin return 5; end;
begin
  process
    variable b : boolean;
  begin
    b := abs ci < 1;
    report "b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: lr4 a case selector that negates an INTEGER constant with a declared "-" returning a user integer type
-- TOOLS: nvc=accept ghdl=reject
-- LRM: 10.9, 12.3, 12.4, 12.5
-- RUN: lr4 nvc=i=1 ghdl=(rejected)
-- ERROR: DT0305 -ci
entity lr4 is end;
architecture t of lr4 is
  type my_int is range 0 to 100;
  constant ci : integer := 4;
  constant cm : my_int := 5;
  function "-" (x : integer) return my_int is begin return 5; end;
begin
  process
    variable i : integer := 0;
  begin
    case -ci is when cm => i := 1; when others => i := 2; end case;
    report "i=" & integer'image(i);
    wait;
  end process;
end;
