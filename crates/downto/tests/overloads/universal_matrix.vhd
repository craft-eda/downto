-- The universal operand matrix: literals, attributes and physical quotients
-- in typed contexts, with and without an explicit INTEGER "+" imported.

-- CASE: m01 constant c : ... := 1 + 2
-- TOOLS: accept
-- ROW: 1 + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
entity e_m01 is end;
architecture t of e_m01 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := 1 + 2;
begin
end;

-- CASE: m02 constant c : ... := 1 + 2
-- TOOLS: accept
-- RUN: e_m02 c=42
-- ROW: 1 + 2 => std.standard.integer via work.pk."+"
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e_m02 is end;
architecture t of e_m02 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := 1 + 2;
begin
  process begin report "c=" & integer'image(c); wait; end process;
end;

-- CASE: m03 constant c : ... := 1.0 + 2.0
-- TOOLS: accept
-- ROW: 1.0 + 2.0 => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 => std.standard.real (from universal_real)
-- ROW: 2.0 => std.standard.real (from universal_real)
entity e_m03 is end;
architecture t of e_m03 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : real := 1.0 + 2.0;
begin
end;

-- CASE: m04 constant c : ... := 1 + 2
-- TOOLS: accept
-- ROW: 1 + 2 => work.e_m04(t).my_int via implicit "+" [work.e_m04(t).my_int, work.e_m04(t).my_int] of work.e_m04(t).my_int
-- ROW: 1 => work.e_m04(t).my_int (from universal_integer)
-- ROW: 2 => work.e_m04(t).my_int (from universal_integer)
entity e_m04 is end;
architecture t of e_m04 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_int := 1 + 2;
begin
end;

-- CASE: m05 constant c : ... := 1.0 * 2.0
-- TOOLS: accept
-- ROW: 1.0 * 2.0 => work.e_m05(t).my_real via implicit "*" [work.e_m05(t).my_real, work.e_m05(t).my_real] of work.e_m05(t).my_real
-- ROW: 1.0 => work.e_m05(t).my_real (from universal_real)
-- ROW: 2.0 => work.e_m05(t).my_real (from universal_real)
entity e_m05 is end;
architecture t of e_m05 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_real := 1.0 * 2.0;
begin
end;

-- CASE: m06 constant c : ... := 1.0 * 2
-- TOOLS: reject
-- ERROR: DT0302 1.0 * 2
entity e_m06 is end;
architecture t of e_m06 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : real := 1.0 * 2;
begin
end;

-- CASE: m07 constant c : ... := 2 * 1.0
-- TOOLS: reject
-- ERROR: DT0302 2 * 1.0
entity e_m07 is end;
architecture t of e_m07 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : real := 2 * 1.0;
begin
end;

-- CASE: m08 constant c : ... := 1.0 / 2
-- TOOLS: reject
-- ERROR: DT0302 1.0 / 2
entity e_m08 is end;
architecture t of e_m08 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : real := 1.0 / 2;
begin
end;

-- CASE: m09 constant c : ... := f(1)
-- TOOLS: accept
-- RUN: e_m09 c=1
-- ROW: f(1) => std.standard.integer via work.e_m09(t).f[1]
-- ROW: 1 => std.standard.integer (from universal_integer)
entity e_m09 is end;
architecture t of e_m09 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  function f (x : integer) return integer is begin return x; end;
  function f (x : real) return integer is begin return 0; end;
  constant c : integer := f(1);
begin
  process begin report "c=" & integer'image(c); wait; end process;
end;

-- CASE: m10 constant c : ... := f(1)
-- TOOLS: reject
-- ERROR: DT0305 f(1)
entity e_m10 is end;
architecture t of e_m10 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  function f (x : integer) return integer is begin return x; end;
  function f (x : my_int) return integer is begin return 0; end;
  constant c : integer := f(1);
begin
end;

-- CASE: m11 constant c : ... := f(1 + 2)
-- TOOLS: reject
-- ERROR: DT0305 f(1 + 2)
entity e_m11 is end;
architecture t of e_m11 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  function f (x : integer) return integer is begin return x; end;
  function f (x : my_int) return integer is begin return 0; end;
  constant c : integer := f(1 + 2);
begin
end;

-- CASE: m12 constant c : ... := integer'(1 + 2)
-- TOOLS: accept
-- ROW: integer'(1 + 2) => std.standard.integer qualified
-- ROW: (1 + 2) => std.standard.integer
-- ROW: 1 + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
entity e_m12 is end;
architecture t of e_m12 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := integer'(1 + 2);
begin
end;

-- CASE: m13 constant c : ... := 1 + 2 = 3
-- TOOLS: accept
-- ROW: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 => universal_integer
entity e_m13 is end;
architecture t of e_m13 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : boolean := 1 + 2 = 3;
begin
end;

-- CASE: m14 constant c : ... := 1 + 2 = 3
-- TOOLS: accept
-- RUN: e_m14 nvc=c=false ghdl=c=true
-- UNDECIDED: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 => universal_integer
-- UNDECIDED: 2 => universal_integer
-- UNDECIDED: 3 => universal_integer
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e_m14 is end;
architecture t of e_m14 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : boolean := 1 + 2 = 3;
begin
  process begin report "c=" & boolean'image(c); wait; end process;
end;

-- CASE: m15 constant c : ... := bv'length + 1
-- TOOLS: accept
-- ROW: bv'length + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: bv'length => std.standard.integer (from universal_integer) attribute length
-- ROW: bv => std.standard.bit_vector
-- ROW: 1 => std.standard.integer (from universal_integer)
entity e_m15 is end;
architecture t of e_m15 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := bv'length + 1;
begin
end;

-- CASE: m16 constant c : ... := bv'length + 1
-- TOOLS: accept
-- RUN: e_m16 c=42
-- ROW: bv'length + 1 => std.standard.integer via work.pk."+"
-- ROW: bv'length => std.standard.integer (from universal_integer) attribute length
-- ROW: bv => std.standard.bit_vector
-- ROW: 1 => std.standard.integer (from universal_integer)
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e_m16 is end;
architecture t of e_m16 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := bv'length + 1;
begin
  process begin report "c=" & integer'image(c); wait; end process;
end;

-- CASE: m17 constant c : ... := 2 * 1 ns
-- TOOLS: accept
-- ROW: 2 * 1 ns => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: 1 ns => std.standard.time
entity e_m17 is end;
architecture t of e_m17 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : time := 2 * 1 ns;
begin
end;

-- CASE: m18 constant c : ... := 10 ns / 1 ps
-- TOOLS: accept
-- ROW: 10 ns / 1 ps => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 10 ns => std.standard.time
-- ROW: 1 ps => std.standard.time
entity e_m18 is end;
architecture t of e_m18 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := 10 ns / 1 ps;
begin
end;

-- CASE: m19 constant c : ... := 10 ns / 1 ps
-- TOOLS: accept
-- ROW: 10 ns / 1 ps => work.e_m19(t).my_int (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 10 ns => std.standard.time
-- ROW: 1 ps => std.standard.time
entity e_m19 is end;
architecture t of e_m19 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_int := 10 ns / 1 ps;
begin
end;

-- CASE: m20 constant c : ... := (1) + (2)
-- TOOLS: accept
-- ROW: (1) + (2) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: (1) => std.standard.integer (from universal_integer)
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: (2) => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
entity e_m20 is end;
architecture t of e_m20 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := (1) + (2);
begin
end;

-- CASE: m21 constant c : ... := (3)
-- TOOLS: accept
-- ROW: (3) => work.e_m21(t).my_int (from universal_integer)
-- ROW: 3 => work.e_m21(t).my_int (from universal_integer)
entity e_m21 is end;
architecture t of e_m21 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_int := (3);
begin
end;

-- CASE: m22 constant c : ... := -1
-- TOOLS: accept
-- ROW: -1 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 1 => std.standard.integer (from universal_integer)
entity e_m22 is end;
architecture t of e_m22 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := -1;
begin
end;

-- CASE: m23 constant c : ... := 2 ** 3
-- TOOLS: accept
-- ROW: 2 ** 3 => work.e_m23(t).my_int via implicit "**" [work.e_m23(t).my_int, std.standard.integer] of work.e_m23(t).my_int
-- ROW: 2 => work.e_m23(t).my_int (from universal_integer)
-- ROW: 3 => std.standard.integer (from universal_integer)
entity e_m23 is end;
architecture t of e_m23 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_int := 2 ** 3;
begin
end;

-- CASE: m24 constant c : ... := 2.0 ** 3
-- TOOLS: accept
-- ROW: 2.0 ** 3 => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 => std.standard.real (from universal_real)
-- ROW: 3 => std.standard.integer (from universal_integer)
entity e_m24 is end;
architecture t of e_m24 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : real := 2.0 ** 3;
begin
end;

-- CASE: m25 constant c : ... := n + 1
-- TOOLS: accept
-- ROW: n + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: n => std.standard.integer
-- ROW: 1 => std.standard.integer (from universal_integer)
entity e_m25 is end;
architecture t of e_m25 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant n : integer := 3;
  constant c : integer := n + 1;
begin
end;

-- CASE: m26 constant c : ... := bv'length
-- TOOLS: nvc=reject ghdl=accept
-- UNDECIDED: bv'length => work.e_m26(t).my_int (from universal_integer) attribute length
-- UNDECIDED: bv => std.standard.bit_vector
entity e_m26 is end;
architecture t of e_m26 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_int := bv'length;
begin
end;

-- CASE: m27 constant c : ... := bv'length + 1
-- TOOLS: nvc=reject ghdl=accept
-- UNDECIDED: bv'length + 1 => work.e_m27(t).my_int via implicit "+" [work.e_m27(t).my_int, work.e_m27(t).my_int] of work.e_m27(t).my_int
-- UNDECIDED: bv'length => work.e_m27(t).my_int (from universal_integer) attribute length
-- UNDECIDED: bv => std.standard.bit_vector
-- UNDECIDED: 1 => work.e_m27(t).my_int (from universal_integer)
entity e_m27 is end;
architecture t of e_m27 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : my_int := bv'length + 1;
begin
end;

-- CASE: m28 constant c : ... := (1 + 2) * 3
-- TOOLS: accept
-- RUN: e_m28 c=126
-- ROW: (1 + 2) * 3 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: (1 + 2) => std.standard.integer
-- ROW: 1 + 2 => std.standard.integer via work.pk."+"
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: 3 => std.standard.integer (from universal_integer)
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e_m28 is end;
architecture t of e_m28 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := (1 + 2) * 3;
begin
  process begin report "c=" & integer'image(c); wait; end process;
end;

-- CASE: m29 constant c : ... := 1.5 * (2 + 3)
-- TOOLS: reject
-- ERROR: DT0302 1.5 * (2 + 3)
entity e_m29 is end;
architecture t of e_m29 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : real := 1.5 * (2 + 3);
begin
end;

-- CASE: m30 constant c : ... := (2 + 3) * 1 ns
-- TOOLS: accept
-- ROW: (2 + 3) * 1 ns => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: (2 + 3) => std.standard.integer
-- ROW: 2 + 3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: 3 => std.standard.integer (from universal_integer)
-- ROW: 1 ns => std.standard.time
entity e_m30 is end;
architecture t of e_m30 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : time := (2 + 3) * 1 ns;
begin
end;

-- CASE: m31 constant c : ... := 10 ns / 1 ps + 1
-- TOOLS: accept
-- ROW: 10 ns / 1 ps + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 10 ns / 1 ps => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 10 ns => std.standard.time
-- ROW: 1 ps => std.standard.time
-- ROW: 1 => std.standard.integer (from universal_integer)
entity e_m31 is end;
architecture t of e_m31 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := 10 ns / 1 ps + 1;
begin
end;

-- CASE: m32 constant c : ... := 1 + 2
-- TOOLS: accept
-- RUN: e_m32 c=1
-- ROW: 1 + 2 => work.e_m32(t).t via work.e_m32(t)."+"
-- ROW: 1 => work.e_m32(t).t (from universal_integer)
-- ROW: 2 => work.e_m32(t).t (from universal_integer)
entity e_m32 is end;
architecture t of e_m32 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  type t is range 0 to 9;
  function "+" (a, b : t) return t is begin return a; end;
  constant c : t := 1 + 2;
begin
  process begin report "c=" & t'image(c); wait; end process;
end;

-- CASE: m33 constant c : ... := g(1 + 2)
-- TOOLS: accept
-- RUN: e_m33 c=true
-- ROW: g(1 + 2) => std.standard.boolean via work.e_m33(t).g[1]
-- ROW: 1 + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
entity e_m33 is end;
architecture t of e_m33 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  function g (x : integer) return boolean is begin return true; end;
  function g (x : real) return boolean is begin return false; end;
  constant c : boolean := g(1 + 2);
begin
  process begin report "c=" & boolean'image(c); wait; end process;
end;

-- CASE: m34 constant c : ... := 1.0 = 1
-- TOOLS: reject
-- ERROR: DT0315 1.0 = 1
entity e_m34 is end;
architecture t of e_m34 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : boolean := 1.0 = 1;
begin
end;

-- CASE: m35 constant c : ... := integer(1 + 2)
-- TOOLS: accept
-- ROW: integer(1 + 2) => std.standard.integer conversion
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
entity e_m35 is end;
architecture t of e_m35 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := integer(1 + 2);
begin
end;

-- CASE: m36 constant c : ... := 3 mod 2 + bv'length * 2
-- TOOLS: accept
-- ROW: 3 mod 2 + bv'length * 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 mod 2 => std.standard.integer via implicit "mod" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: bv'length * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: bv'length => std.standard.integer (from universal_integer) attribute length
-- ROW: bv => std.standard.bit_vector
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
entity e_m36 is end;
architecture t of e_m36 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal bv : bit_vector(0 to 7);
  constant c : integer := 3 mod 2 + bv'length * 2;
begin
end;
