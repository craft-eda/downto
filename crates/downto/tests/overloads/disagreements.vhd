-- Programs on which NVC 1.23.1 and GHDL 6.1.0 disagree, in what they accept
-- or in the value they print. Typing diagnoses none of them: it defers the
-- expression or makes the choice decision 0016 records.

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

-- CASE: d03 a relation argument left universal is the one legal interpretation; NVC takes it, GHDL reports the call ambiguous
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d03 nvc=i=1 ghdl=(rejected)
-- UNDECIDED: f(1 + 2 = 3) => std.standard.integer via work.d03(t).f[1]
-- UNDECIDED: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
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

-- CASE: d04 a relation argument left universal is the one legal interpretation; NVC takes the other, GHDL reports the call ambiguous
-- TOOLS: nvc=accept ghdl=reject
-- RUN: d04 nvc=i=2 ghdl=(rejected)
-- UNDECIDED: f(1 + 2 = 3, 4) => std.standard.integer via work.d04(t).f[1]
-- UNDECIDED: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 4 => work.d04(t).my_int (from universal_integer)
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
