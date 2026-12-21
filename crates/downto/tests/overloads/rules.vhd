-- One rule per case, each in the smallest program that shows it: hiding,
-- visibility, matching relations, universal operands, user operators,
-- discrete ranges and unknown operands.

-- CASE: b1 an imported INTEGER "+" called for literal operands
-- TOOLS: accept
-- RUN: b1 c=42
-- ROW: 1 + 2 => std.standard.integer via work.pk."+"
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: "c=" & integer'image(c) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(c) => std.standard.string attribute image
-- ROW: 42 => std.standard.integer (from universal_integer)
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is
  begin
    return 42;
  end function;
end package body;
use work.pk.all;
entity b1 is end;
architecture t of b1 is
  constant c : integer := 1 + 2;
begin
  process begin
    report "c=" & integer'image(c);
    wait;
  end process;
end;

-- CASE: c1 a subprogram declared after the call is not a candidate
-- TOOLS: accept
-- ROW: f(1) => std.standard.integer via work.c1(t).f[1]
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: f(integer'(1)) => std.standard.integer via work.c1(t).f[1]
-- ROW: integer'(1) => std.standard.integer qualified
-- ROW: (1) => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
entity c1 is end;
architecture t of c1 is
  type my_int is range 0 to 100;
  function f (x : integer) return integer is begin return x; end function;
  constant c : integer := f(1);
  function f (x : my_int) return integer is begin return 2; end function;
  constant d : integer := f(integer'(1));
begin
end;

-- CASE: c2 a body-only subprogram declared after the call is not a candidate
-- TOOLS: accept
-- ROW: f(1) => std.standard.integer via work.c2p.f
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
package c2p is
  type my_int is range 0 to 100;
  function f (x : integer) return integer;
end package;
package body c2p is
  function f (x : integer) return integer is begin return x; end function;
  constant c : integer := f(1);
  function f (x : my_int) return integer is begin return 2; end function;
end package body;

-- CASE: c3 a subprogram of another process is not a candidate
-- TOOLS: accept
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: f(1) => std.standard.integer via work.c3(t).f
-- ROW: 1 => std.standard.integer (from universal_integer)
entity c3 is end;
architecture t of c3 is
  type my_int is range 0 to 100;
  function f (x : integer) return integer is begin return x; end function;
begin
  p1: process
    function f (x : my_int) return integer is begin return 2; end function;
  begin
    wait;
  end process;
  p2: process
    variable v : integer;
  begin
    v := f(1);
    wait;
  end process;
end;

-- CASE: c4 body-only homographs told apart by qualified actuals
-- TOOLS: accept
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: f(my_int'(1)) => std.standard.integer via work.c4p(body).f[2]
-- ROW: my_int'(1) => work.c4p.my_int qualified
-- ROW: (1) @1 => work.c4p.my_int (from universal_integer)
-- ROW: 1 @1 => work.c4p.my_int (from universal_integer)
-- ROW: f(integer'(1)) => std.standard.integer via work.c4p.f
-- ROW: integer'(1) => std.standard.integer qualified
-- ROW: (1) @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
package c4p is
  type my_int is range 0 to 100;
  function f (x : integer) return integer;
end package;
package body c4p is
  function f (x : integer) return integer is begin return x; end function;
  function f (x : my_int) return integer is begin return 2; end function;
  constant c : integer := f(my_int'(1));
  constant d : integer := f(integer'(1));
end package body;

-- CASE: m1 an explicit "?=" hides the predefined one
-- TOOLS: accept
-- ROW: '1' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: a ?= b => ieee.std_logic_1164.std_ulogic via work.m1(t)."?="
library ieee;
use ieee.std_logic_1164.all;
entity m1 is end;
architecture t of m1 is
  function "?=" (l, r : std_ulogic) return std_ulogic is begin return '1'; end function;
  signal a, b, y : std_ulogic;
begin
  y <= a ?= b;
end;

-- CASE: m2 the matching relations of STD_ULOGIC are not visible without a use clause
-- TOOLS: reject
-- ERROR: DT0315 a ?= b
library ieee;
entity m2 is end;
architecture t of m2 is
  signal a, b, y : ieee.std_logic_1164.std_ulogic;
begin
  y <= a ?= b;
end;

-- CASE: m3 matching relations of BIT and STD_ULOGIC
-- TOOLS: accept
-- ROW: 3 => std.standard.integer (from universal_integer)
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: a ?= b @1 => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: v ?= w @1 => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: a ?/= '0' => ieee.std_logic_1164.std_ulogic via implicit "?/=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '0' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: a ?< b => ieee.std_logic_1164.std_ulogic via implicit "?<" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: v ?/= "0000" => ieee.std_logic_1164.std_ulogic via implicit "?/=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: bb ?= '1' => std.standard.bit via implicit "?=" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: '1' @1 => std.standard.bit via std.standard.'1'[1]
-- ROW: bvv ?= "01" => std.standard.bit via implicit "?=" [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- ROW: (a ?= b) and (v ?= w) => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."and"[1]
-- ROW: a ?= b @2 => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: v ?= w @2 => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: ?? a ?= '1' => condition via ieee.std_logic_1164."??"
-- ROW: a ?= '1' => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
library ieee;
use ieee.std_logic_1164.all;
entity m3 is end;
architecture t of m3 is
  signal a, b, y : std_ulogic;
  signal v, w : std_ulogic_vector(3 downto 0);
  signal bb : bit; signal bvv : bit_vector(1 downto 0);
begin
  y <= a ?= b;
  y <= v ?= w;
  y <= a ?/= '0';
  y <= a ?< b;
  y <= v ?/= "0000";
  bb <= bb ?= '1';
  bb <= bvv ?= "01";
  y <= (a ?= b) and (v ?= w);
  process begin
    if a ?= '1' then null; end if;
    wait;
  end process;
end;

-- CASE: mm1 every matching relation of BIT and STD_ULOGIC
-- TOOLS: accept
-- ROW: 3 => std.standard.integer (from universal_integer)
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: a ?= b => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: a ?/= b => ieee.std_logic_1164.std_ulogic via implicit "?/=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: a ?< b => ieee.std_logic_1164.std_ulogic via implicit "?<" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: a ?<= b => ieee.std_logic_1164.std_ulogic via implicit "?<=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: a ?> b => ieee.std_logic_1164.std_ulogic via implicit "?>" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: a ?>= b => ieee.std_logic_1164.std_ulogic via implicit "?>=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: v ?= w => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: v ?/= w => ieee.std_logic_1164.std_ulogic via implicit "?/=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: p ?= q => std.standard.bit via implicit "?=" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: p ?< q => std.standard.bit via implicit "?<" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: bp ?= bq => std.standard.bit via implicit "?=" [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- ROW: ?? a ?= '1' => condition via ieee.std_logic_1164."??"
-- ROW: a ?= '1' => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: ?? p ?= '1' => condition via implicit "??" [std.standard.bit] of std.standard.bit
-- ROW: p ?= '1' => std.standard.bit via implicit "?=" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: '1' @2 => std.standard.bit via std.standard.'1'[1]
library ieee;
use ieee.std_logic_1164.all;
entity mm1 is end;
architecture t of mm1 is
  signal a, b, y : std_ulogic;
  signal v, w : std_logic_vector(3 downto 0);
  signal p, q, z : bit;
  signal bp, bq : bit_vector(1 downto 0);
begin
  y <= a ?= b; y <= a ?/= b; y <= a ?< b; y <= a ?<= b; y <= a ?> b; y <= a ?>= b;
  y <= v ?= w; y <= v ?/= w;
  z <= p ?= q; z <= p ?< q; z <= bp ?= bq;
  process begin
    if a ?= '1' then null; end if;
    if p ?= '1' then null; end if;
    wait;
  end process;
end;

-- CASE: mm2 a user enumeration has no predefined "?="
-- TOOLS: reject
-- ERROR: DT0315 a ?= b
entity mm2 is end;
architecture t of mm2 is
  type st is (s0, s1);
  signal a, b : st;
  signal y : st;
begin
  y <= a ?= b;
end;

-- CASE: mm3 a user enumeration has no predefined "?=", in a BOOLEAN context
-- TOOLS: reject
-- ERROR: DT0315 a ?= b
entity mm3 is end;
architecture t of mm3 is
  type st is (s0, s1);
  signal a, b : st;
  signal y : boolean;
begin
  y <= a ?= b;
end;

-- CASE: mm4 an explicit "?=" of a user enumeration
-- TOOLS: accept
-- ROW: '1' => work.mm4(t).st via work.mm4(t).'1'
-- ROW: a ?= b => work.mm4(t).st via work.mm4(t)."?="
entity mm4 is end;
architecture t of mm4 is
  type st is ('0', '1');
  function "?=" (l, r : st) return st is begin return '1'; end;
  signal a, b, y : st;
begin
  y <= a ?= b;
end;

-- CASE: mm5 a use clause of STD_ULOGIC alone makes its matching relations visible
-- TOOLS: accept
-- ROW: a ?= b => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
library ieee;
use ieee.std_logic_1164.std_ulogic;
entity mm5 is end;
architecture t of mm5 is
  signal a, b, y : std_ulogic;
begin
  y <= a ?= b;
end;

-- CASE: mm6 an imported explicit "?=" of STD_ULOGIC
-- TOOLS: accept
-- ROW: a ?= b => ieee.std_logic_1164.std_ulogic via work.mp."?="
-- ROW: '1' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
library ieee;
use ieee.std_logic_1164.all;
package mp is
  function "?=" (l, r : std_ulogic) return std_ulogic;
end package;
package body mp is
  function "?=" (l, r : std_ulogic) return std_ulogic is begin return '1'; end;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.mp.all;
entity mm6 is end;
architecture t of mm6 is
  signal a, b, y : std_ulogic;
begin
  y <= a ?= b;
end;

-- CASE: ur the result of a universal operator does not convert
-- TOOLS: reject
-- ERROR: DT0302 1.0 * 2
entity ur is end;
architecture t of ur is
  constant UR : real := 1.0 * 2;
begin end;

-- CASE: v1 a relation of two universal expressions
-- TOOLS: accept
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
entity v1 is end;
architecture t of v1 is
  constant B2 : boolean := 2 * 3 > 1 + 4;
begin end;

-- CASE: v2 relations of universal expressions in declarations and statements
-- TOOLS: accept
-- ROW: 7 => std.standard.integer (from universal_integer)
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: (1 + 2) = (2 + 1) => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length * 2 = s'length + 8 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @1 => universal_integer attribute length
-- ROW: s'length + 8 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @2 => universal_integer attribute length
-- ROW: 2 ** 3 /= 4 * 2 => std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 4 * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length - 1 > 0 + 0 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @3 => universal_integer attribute length
-- ROW: 0 + 0 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
entity v2 is end;
architecture t of v2 is
  signal s : bit_vector(7 downto 0);
  constant B3 : boolean := (1 + 2) = (2 + 1);
  constant B4 : boolean := s'length * 2 = s'length + 8;
  constant B5 : boolean := 2 ** 3 /= 4 * 2;
begin
  process begin
    if 2 * 3 > 1 + 4 then null; end if;
    assert s'length - 1 > 0 + 0;
    wait;
  end process;
end;

-- CASE: w4 a call through a generic instance takes the explicit operator in its context
-- TOOLS: accept
-- RUN: w4 b=true
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 42 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) => std.standard.string attribute image
-- ROW: f(2) < 1 + 1 => std.standard.boolean via implicit "<" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: f(2) => std.standard.integer via work.gqi4.f[2]
-- ROW: 1 + 1 => std.standard.integer via work.plus4."+"
package gq4 is
  generic (type t);
  function f (x : t) return integer;
  function f (x : integer) return integer;
end package;
package body gq4 is
  function f (x : t) return integer is begin return 1; end;
  function f (x : integer) return integer is begin return 2; end;
end package body;
package gqi4 is new work.gq4 generic map (t => real);
package plus4 is
  function "+" (l, r : integer) return integer;
end package;
package body plus4 is
  function "+" (l, r : integer) return integer is begin return 42; end;
end package body;
use work.gqi4.all;
use work.plus4.all;
entity w4 is end;
architecture t of w4 is
begin
  process
    variable b : boolean;
  begin
    b := f(2) < 1 + 1;
    report "b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: w5 a protected method call as an operand
-- TOOLS: accept
-- RUN: w5 b=true
-- ROW: 42 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) => std.standard.string attribute image
-- ROW: c.get < 1 + 1 => std.standard.boolean via implicit "<" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: c.get => std.standard.integer via work.plus5.counter.get
-- ROW: 1 + 1 => std.standard.integer via work.plus5."+"
package plus5 is
  function "+" (l, r : integer) return integer;
  type counter is protected
    impure function get return integer;
  end protected;
end package;
package body plus5 is
  function "+" (l, r : integer) return integer is begin return 42; end;
  type counter is protected body
    impure function get return integer is begin return 2; end;
  end protected body;
end package body;
use work.plus5.all;
entity w5 is end;
architecture t of w5 is
  shared variable c : counter;
begin
  process
    variable b : boolean;
  begin
    b := c.get < 1 + 1;
    report "b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: x1 an array conversion between different index types
-- TOOLS: nvc=reject ghdl=accept
-- UNDECIDED: 0 => std.standard.integer (from universal_integer)
-- UNDECIDED: 2 => std.standard.integer (from universal_integer)
-- UNDECIDED: a_enum(c1) => work.x1(t).a_enum conversion
entity x1 is end;
architecture t of x1 is
  type color is (red, green, blue);
  type a_int is array (0 to 2) of bit;
  type a_enum is array (color) of bit;
  constant c1 : a_int := "101";
  constant c2 : a_enum := a_enum(c1);
begin
end;

-- CASE: h2 an indexed call without arguments against a call with one
-- TOOLS: nvc=accept ghdl=reject
-- RUN: h2 nvc=v=100 ghdl=(rejected)
-- UNDECIDED: 0 => std.standard.integer (from universal_integer)
-- UNDECIDED: 3 => std.standard.integer (from universal_integer)
-- UNDECIDED: 5 => std.standard.integer (from universal_integer)
-- UNDECIDED: 6 => std.standard.integer (from universal_integer)
-- UNDECIDED: 7 => std.standard.integer (from universal_integer)
-- UNDECIDED: 8 => std.standard.integer (from universal_integer)
-- UNDECIDED: 100 => std.standard.integer (from universal_integer)
-- UNDECIDED: h(2) => std.standard.integer index
-- UNDECIDED: 2 => std.standard.integer (from universal_integer)
-- UNDECIDED: "v=" & integer'image(v) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- UNDECIDED: integer'image(v) => std.standard.string attribute image
entity h2 is end;
architecture t of h2 is
  type arr is array (0 to 3) of integer;
  function h return arr is begin return (5, 6, 7, 8); end;
  function h (i : integer) return integer is begin return 100; end;
begin
  process
    variable v : integer;
  begin
    v := h(2);
    report "v=" & integer'image(v);
    wait;
  end process;
end;

-- CASE: u2a imported and local user operators on literal operands
-- TOOLS: accept
-- RUN: u2 42 5 7.0 9 42 (NVC writes the real as 7)
-- ROW: 42 => std.standard.integer (from universal_integer)
-- ROW: 7.0 => std.standard.real (from universal_real)
-- ROW: 9 => work.iop.my_int (from universal_integer)
-- ROW: 5 @1 => std.standard.integer (from universal_integer)
-- ROW: 1 + 2 => std.standard.integer via work.iop."+"
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @1 => std.standard.integer via work.u2(t)."*"
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 2.0 * 3.0 => std.standard.real via work.iop."*"
-- ROW: 2.0 => std.standard.real (from universal_real)
-- ROW: 3.0 => std.standard.real (from universal_real)
-- ROW: 5 - 3 => work.iop.my_int via work.iop."-"
-- ROW: 5 @2 => work.iop.my_int (from universal_integer)
-- ROW: 3 @2 => work.iop.my_int (from universal_integer)
-- ROW: 1 + 2 * 3 => std.standard.integer via work.iop."+"
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @2 => std.standard.integer via work.u2(t)."*"
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: integer'image(a) & " " & integer'image(b) & " " & real'image(c) & " " & my_int'image(d) & " " & integer'image(e) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " & integer'image(b) & " " & real'image(c) & " " & my_int'image(d) & " " => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " & integer'image(b) & " " & real'image(c) & " " & my_int'image(d) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " & integer'image(b) & " " & real'image(c) & " " => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " & integer'image(b) & " " & real'image(c) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " & integer'image(b) & " " => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " & integer'image(b) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) & " " => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(a) => std.standard.string attribute image
-- ROW: integer'image(b) => std.standard.string attribute image
-- ROW: real'image(c) => std.standard.string attribute image
-- ROW: my_int'image(d) => std.standard.string attribute image
-- ROW: integer'image(e) => std.standard.string attribute image
-- user operators: imported, local, hidden
package iop is
  type my_int is range 0 to 1000;
  function "+" (l, r : integer) return integer;
  function "*" (l, r : real) return real;
  function "-" (l, r : my_int) return my_int;
end package;
package body iop is
  function "+" (l, r : integer) return integer is begin return 42; end;
  function "*" (l, r : real) return real is begin return 7.0; end;
  function "-" (l, r : my_int) return my_int is begin return 9; end;
end package body;
use work.iop.all;
entity u2 is end;
architecture t of u2 is
  function "*" (l, r : integer) return integer is begin return 5; end;
  constant a : integer := 1 + 2;
  constant b : integer := 2 * 3;
  constant c : real := 2.0 * 3.0;
  constant d : my_int := 5 - 3;
  constant e : integer := 1 + 2 * 3;
begin
  process begin
    report integer'image(a) & " " & integer'image(b) & " " & real'image(c) & " " & my_int'image(d) & " " & integer'image(e);
    wait;
  end process;
end;

-- CASE: u2f a relation of universal expressions with a local INTEGER "*"
-- TOOLS: accept
-- RUN: u2f nvc=f=false ghdl=f=true
-- UNDECIDED: 5 => std.standard.integer (from universal_integer)
-- UNDECIDED: 2 * 3 = 6 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: "f=" & boolean'image(f) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- UNDECIDED: boolean'image(f) => std.standard.string attribute image
entity u2f is end;
architecture t of u2f is
  function "*" (l, r : integer) return integer is begin return 5; end;
  constant f : boolean := 2 * 3 = 6;
begin
  process begin
    report "f=" & boolean'image(f);
    wait;
  end process;
end;

-- CASE: w1 exponentiation, shifts, mod and rem, and deep universal trees
-- TOOLS: accept
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: 7 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @4 => std.standard.integer (from universal_integer)
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: 2 ** 3 @1 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: i ** 2 @1 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: m ** 2 @1 => work.w1(t).my_int via implicit "**" [work.w1(t).my_int, std.standard.integer] of work.w1(t).my_int
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: 2 ** 3 @2 => work.w1(t).my_int via implicit "**" [work.w1(t).my_int, std.standard.integer] of work.w1(t).my_int
-- ROW: 2 @4 => work.w1(t).my_int (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: 2.0 ** 3 => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 @1 => std.standard.real (from universal_real)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: r ** 2 => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
-- ROW: 2.0 ** 2 => work.w1(t).my_real via implicit "**" [work.w1(t).my_real, std.standard.integer] of work.w1(t).my_real
-- ROW: 2.0 @2 => work.w1(t).my_real (from universal_real)
-- ROW: 2 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 ** 3 = 8 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 @3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 2 ** N > 7 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** N => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: i ** 2 > 2 ** 3 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: i ** 2 @2 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @9 => std.standard.integer (from universal_integer)
-- ROW: 2 ** 3 @4 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @10 => std.standard.integer (from universal_integer)
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: m ** 2 > 3 + 4 => std.standard.boolean via implicit ">" [work.w1(t).my_int, work.w1(t).my_int] of work.w1(t).my_int
-- ROW: m ** 2 @2 => work.w1(t).my_int via implicit "**" [work.w1(t).my_int, std.standard.integer] of work.w1(t).my_int
-- ROW: 2 @11 => std.standard.integer (from universal_integer)
-- ROW: 3 + 4 @1 => work.w1(t).my_int via implicit "+" [work.w1(t).my_int, work.w1(t).my_int] of work.w1(t).my_int
-- ROW: 3 @7 => work.w1(t).my_int (from universal_integer)
-- ROW: 4 @1 => work.w1(t).my_int (from universal_integer)
-- ROW: (1 + 2) ** 2 = 9 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) ** 2 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 1 + 2 @1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 @13 => std.standard.integer (from universal_integer)
-- ROW: bv sll 1 + 1 => std.standard.bit_vector via implicit "sll" [std.standard.bit_vector, std.standard.integer] of std.standard.bit_vector
-- ROW: 1 + 1 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: bv ror 2 * 1 => std.standard.bit_vector via implicit "ror" [std.standard.bit_vector, std.standard.integer] of std.standard.bit_vector
-- ROW: 2 * 1 @1 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @14 => std.standard.integer (from universal_integer)
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: a sll 2 ** 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."sll"[1]
-- ROW: 2 ** 1 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @15 => std.standard.integer (from universal_integer)
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: shift_left(a, 1 + 1) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.shift_left[1]
-- ROW: 1 + 1 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: 7 mod 3 + i rem 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 7 mod 3 @1 => std.standard.integer via implicit "mod" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 7 @6 => std.standard.integer (from universal_integer)
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: i rem 2 => std.standard.integer via implicit "rem" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @16 => std.standard.integer (from universal_integer)
-- ROW: 7 mod 3 = 1 rem 1 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 7 mod 3 @2 => universal_integer via implicit "mod" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 rem 1 => universal_integer via implicit "rem" [universal_integer, universal_integer] of universal_integer
-- ROW: i mod 3 = 1 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: i mod 3 => std.standard.integer via implicit "mod" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @10 => std.standard.integer (from universal_integer)
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 > 1 + 4 @1 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 @1 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 4 @1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) = (2 + 1) => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 @2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length * 2 = s'length + 8 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @1 => universal_integer attribute length
-- ROW: s'length + 8 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @2 => universal_integer attribute length
-- ROW: 2 ** 3 /= 4 * 2 => std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 @5 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 3 @12 => std.standard.integer (from universal_integer)
-- ROW: 4 * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length - 1 > 0 + 0 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @3 => universal_integer attribute length
-- ROW: 0 + 0 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: (2 * (3 + 1)) - 1 > ((1 + 1) * 2) => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: (2 * (3 + 1)) - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * (3 + 1) => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 3 + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 1) * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 1 @3 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * (i + 1) > (3 + 4) * 2 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 * (i + 1) => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @25 => std.standard.integer (from universal_integer)
-- ROW: i + 1 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @19 => std.standard.integer (from universal_integer)
-- ROW: (3 + 4) * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 + 4 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @14 => std.standard.integer (from universal_integer)
-- ROW: 4 @4 => std.standard.integer (from universal_integer)
-- ROW: 2 @26 => std.standard.integer (from universal_integer)
-- ROW: (i + 1) * 2 = 3 * (4 - 1) => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: (i + 1) * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: i + 1 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @20 => std.standard.integer (from universal_integer)
-- ROW: 2 @27 => std.standard.integer (from universal_integer)
-- ROW: 3 * (4 - 1) => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @15 => std.standard.integer (from universal_integer)
-- ROW: 4 - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 4 @5 => std.standard.integer (from universal_integer)
-- ROW: 1 @21 => std.standard.integer (from universal_integer)
-- ROW: a + 1 = b - 1 => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: a + 1 @1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: 1 @22 => std.standard.integer (from universal_integer)
-- ROW: b - 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."-"[8]
-- ROW: 1 @23 => std.standard.integer (from universal_integer)
-- ROW: to_integer(a) * 2 > 3 + 4 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: to_integer(a) * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: to_integer(a) => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: 2 @28 => std.standard.integer (from universal_integer)
-- ROW: 3 + 4 @3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @16 => std.standard.integer (from universal_integer)
-- ROW: 4 @6 => std.standard.integer (from universal_integer)
-- ROW: to_integer(a + 1) = 2 * 3 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: to_integer(a + 1) => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: a + 1 @2 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: 1 @24 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @29 => std.standard.integer (from universal_integer)
-- ROW: 3 @17 => std.standard.integer (from universal_integer)
-- ROW: resize(a, 9) + 1 > 2 ** 3 => std.standard.boolean via ieee.numeric_std.">"[5]
-- ROW: resize(a, 9) + 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: resize(a, 9) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 9 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @25 => std.standard.integer (from universal_integer)
-- ROW: 2 ** 3 @6 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @30 => std.standard.integer (from universal_integer)
-- ROW: 3 @18 => std.standard.integer (from universal_integer)
-- ROW: g(1 + 2, 3 + 4) = 5 * 1 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: g(1 + 2, 3 + 4) => std.standard.integer via work.w1(t).g[1]
-- ROW: 1 + 2 @3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @26 => std.standard.integer (from universal_integer)
-- ROW: 2 @31 => std.standard.integer (from universal_integer)
-- ROW: 3 + 4 @4 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @19 => std.standard.integer (from universal_integer)
-- ROW: 4 @7 => std.standard.integer (from universal_integer)
-- ROW: 5 * 1 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 5 => std.standard.integer (from universal_integer)
-- ROW: 1 @27 => std.standard.integer (from universal_integer)
-- ROW: g(2 * 3, 1.5 * 2.0) > 1 + 1 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: g(2 * 3, 1.5 * 2.0) => std.standard.integer via work.w1(t).g[2]
-- ROW: 2 * 3 @3 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @32 => std.standard.integer (from universal_integer)
-- ROW: 3 @20 => std.standard.integer (from universal_integer)
-- ROW: 1.5 * 2.0 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.5 => std.standard.real (from universal_real)
-- ROW: 2.0 @3 => std.standard.real (from universal_real)
-- ROW: 1 + 1 @4 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @28 => std.standard.integer (from universal_integer)
-- ROW: 1 @29 => std.standard.integer (from universal_integer)
-- ROW: g(s'length, s'length) > 0 + 1 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: g(s'length, s'length) => std.standard.integer via work.w1(t).g[1]
-- ROW: s'length @4 => std.standard.integer (from universal_integer) attribute length
-- ROW: s'length @5 => std.standard.integer (from universal_integer) attribute length
-- ROW: 0 + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 0 @8 => std.standard.integer (from universal_integer)
-- ROW: 1 @30 => std.standard.integer (from universal_integer)
-- ROW: real(s'length) * 0.5 > 1.0 + 2.0 => std.standard.boolean via implicit ">" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(s'length) * 0.5 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(s'length) => std.standard.real conversion
-- ROW: s'length @6 => universal_integer attribute length
-- ROW: 0.5 => std.standard.real (from universal_real)
-- ROW: 1.0 + 2.0 => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 @1 => std.standard.real (from universal_real)
-- ROW: 2.0 @4 => std.standard.real (from universal_real)
-- ROW: 1.0 * 2.0 = 2.0 + 0.0 => std.standard.boolean via implicit "=" [universal_real, universal_real] of universal_real
-- ROW: 1.0 * 2.0 => universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- ROW: 2.0 + 0.0 => universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- ROW: 10 ns / 1 ns + 1 > 2 * 3 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 10 ns / 1 ns + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 10 ns / 1 ns => universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 2 * 3 @4 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 5 ns + 1 ns > 3 ns * (1 + 1) => std.standard.boolean via implicit ">" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 2 * 5 ns + 1 ns => std.standard.time via implicit "+" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 2 * 5 ns => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 @34 => std.standard.integer (from universal_integer)
-- ROW: 3 ns * (1 + 1) => std.standard.time via implicit "*" [std.standard.time, std.standard.integer] of std.standard.time
-- ROW: 1 + 1 @5 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @32 => std.standard.integer (from universal_integer)
-- ROW: 1 @33 => std.standard.integer (from universal_integer)
-- ROW: abs (1 - 2) = abs (2 - 1) + 0 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: abs (1 - 2) => universal_integer via implicit "abs" [universal_integer] of universal_integer
-- ROW: 1 - 2 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: abs (2 - 1) + 0 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: abs (2 - 1) => universal_integer via implicit "abs" [universal_integer] of universal_integer
-- ROW: 2 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: -(1 + 2) < -(2 * 1) => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- ROW: -(1 + 2) => universal_integer via implicit "-" [universal_integer] of universal_integer
-- ROW: 1 + 2 @4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: -(2 * 1) => universal_integer via implicit "-" [universal_integer] of universal_integer
-- ROW: 2 * 1 @2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 > 1 + 4 and s'length / 2 = 2 * 2 => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: 2 * 3 > 1 + 4 @2 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 @5 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 4 @2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length / 2 = 2 * 2 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length / 2 => universal_integer via implicit "/" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @7 => universal_integer attribute length
-- ROW: 2 * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 + i => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 * 3 @6 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @43 => std.standard.integer (from universal_integer)
-- ROW: 3 @23 => std.standard.integer (from universal_integer)
-- ROW: 1 + 1 @6 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @39 => std.standard.integer (from universal_integer)
-- ROW: 1 @40 => std.standard.integer (from universal_integer)
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity w1 is end;
architecture t of w1 is
  type my_int is range 0 to 1000;
  type my_real is range 0.0 to 100.0;
  function g (a : integer; b : integer) return integer is begin return a; end;
  function g (a : integer; b : real) return integer is begin return a; end;
  signal a, b : unsigned(7 downto 0);
  signal bv : bit_vector(7 downto 0);
  signal s : std_logic_vector(7 downto 0);
  constant N : natural := 3;
begin
  process
    variable i : integer;
    variable m : my_int;
    variable r : real;
    variable mr : my_real;
    variable bo : boolean;
    variable u : unsigned(7 downto 0);
  begin
    i := 2 ** 3;
    i := i ** 2;
    m := m ** 2;
    m := 2 ** 3;
    r := 2.0 ** 3;
    r := r ** 2;
    mr := 2.0 ** 2;
    bo := 2 ** 3 = 8;
    bo := 2 ** N > 7;
    bo := i ** 2 > 2 ** 3;
    bo := m ** 2 > 3 + 4;
    bo := (1 + 2) ** 2 = 9;
    bv <= bv sll 1 + 1;
    bv <= bv ror 2 * 1;
    u := a sll 2 ** 1;
    u := shift_left(a, 1 + 1);
    i := 7 mod 3 + i rem 2;
    bo := 7 mod 3 = 1 rem 1;
    bo := i mod 3 = 1;
    bo := 2 * 3 > 1 + 4;
    bo := (1 + 2) = (2 + 1);
    bo := s'length * 2 = s'length + 8;
    bo := 2 ** 3 /= 4 * 2;
    bo := s'length - 1 > 0 + 0;
    bo := (2 * (3 + 1)) - 1 > ((1 + 1) * 2);
    bo := 2 * (i + 1) > (3 + 4) * 2;
    bo := (i + 1) * 2 = 3 * (4 - 1);
    bo := a + 1 = b - 1;
    bo := to_integer(a) * 2 > 3 + 4;
    bo := to_integer(a + 1) = 2 * 3;
    bo := resize(a, 9) + 1 > 2 ** 3;
    bo := g(1 + 2, 3 + 4) = 5 * 1;
    bo := g(2 * 3, 1.5 * 2.0) > 1 + 1;
    bo := g(s'length, s'length) > 0 + 1;
    bo := real(s'length) * 0.5 > 1.0 + 2.0;
    bo := 1.0 * 2.0 = 2.0 + 0.0;
    bo := 10 ns / 1 ns + 1 > 2 * 3;
    bo := 2 * 5 ns + 1 ns > 3 ns * (1 + 1);
    bo := abs (1 - 2) = abs (2 - 1) + 0;
    bo := -(1 + 2) < -(2 * 1);
    if 2 * 3 > 1 + 4 and s'length / 2 = 2 * 2 then null; end if;
    case 2 * 3 + i is
      when 1 + 1 => null;
      when others => null;
    end case;
    wait;
  end process;
end;

-- CASE: w2 user "**" and functions with one fixed INTEGER parameter
-- TOOLS: accept
-- RUN: w2 m=1 m=1 i=8 i=2 i=1 i=4 i=3 i=4 b=false b=true i=4
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: m ** 2 => work.wp.my_int via work.wp."**"
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: "m=" & my_int'image(m) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: my_int'image(m) @1 => std.standard.string attribute image
-- ROW: 2 ** 3 @1 => work.wp.my_int via work.wp."**"
-- ROW: 2 @3 => work.wp.my_int (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: "m=" & my_int'image(m) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: my_int'image(m) @2 => std.standard.string attribute image
-- ROW: 2 ** 3 @2 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @4 => std.standard.integer (from universal_integer)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @1 => std.standard.string attribute image
-- ROW: h(1, i) => std.standard.integer via work.wp.h[2]
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @2 => std.standard.string attribute image
-- ROW: h(1, m) => std.standard.integer via work.wp.h[1]
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @3 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @3 => std.standard.string attribute image
-- ROW: k(1, 2) @1 => std.standard.integer via work.wp.k[2]
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @4 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @4 => std.standard.string attribute image
-- ROW: k(1, 2.0) => std.standard.integer via work.wp.k[1]
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: 2.0 => std.standard.real (from universal_real)
-- ROW: "i=" & integer'image(i) @5 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @5 => std.standard.string attribute image
-- ROW: k(1 + 1, 2 * 2) => std.standard.integer via work.wp.k[2]
-- ROW: 1 + 1 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: 1 @8 => std.standard.integer (from universal_integer)
-- ROW: 2 * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 @7 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @6 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @6 => std.standard.string attribute image
-- ROW: k(1, 2) = k(1, 2.5) => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: k(1, 2) @2 => std.standard.integer via work.wp.k[2]
-- ROW: 1 @9 => std.standard.integer (from universal_integer)
-- ROW: 2 @8 => std.standard.integer (from universal_integer)
-- ROW: k(1, 2.5) => std.standard.integer via work.wp.k[1]
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: 2.5 => std.standard.real (from universal_real)
-- ROW: "b=" & boolean'image(b) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @1 => std.standard.string attribute image
-- ROW: k(1 + 2, 3) > 1 + 1 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: k(1 + 2, 3) => std.standard.integer via work.wp.k[2]
-- ROW: 1 + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @11 => std.standard.integer (from universal_integer)
-- ROW: 2 @9 => std.standard.integer (from universal_integer)
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 1 + 1 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @12 => std.standard.integer (from universal_integer)
-- ROW: 1 @13 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @2 => std.standard.string attribute image
-- ROW: k(s'length, s'length) => std.standard.integer via work.wp.k[2]
-- ROW: s'length @1 => std.standard.integer (from universal_integer) attribute length
-- ROW: s'length @2 => std.standard.integer (from universal_integer) attribute length
-- ROW: "i=" & integer'image(i) @7 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @7 => std.standard.string attribute image
-- ROW: 1 @1 => work.wp.my_int (from universal_integer)
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 4 => std.standard.integer (from universal_integer)
-- user overloads of ** and of a function with one fixed integer parameter
package wp is
  type my_int is range 0 to 1000;
  function "**" (l : my_int; r : integer) return my_int;
  function h (x : integer; y : my_int) return integer;
  function h (x : integer; y : integer) return integer;
  function k (x : integer; y : real) return integer;
  function k (x : integer; y : integer) return integer;
end package;
package body wp is
  function "**" (l : my_int; r : integer) return my_int is begin return 1; end;
  function h (x : integer; y : my_int) return integer is begin return 1; end;
  function h (x : integer; y : integer) return integer is begin return 2; end;
  function k (x : integer; y : real) return integer is begin return 3; end;
  function k (x : integer; y : integer) return integer is begin return 4; end;
end package body;
use work.wp.all;
entity w2 is end;
architecture t of w2 is
  signal s : bit_vector(3 downto 0);
begin
  process
    variable m : my_int;
    variable i : integer;
    variable b : boolean;
  begin
    m := m ** 2; report "m=" & my_int'image(m);
    m := 2 ** 3; report "m=" & my_int'image(m);
    i := 2 ** 3; report "i=" & integer'image(i);
    i := h(1, i); report "i=" & integer'image(i);
    i := h(1, m); report "i=" & integer'image(i);
    i := k(1, 2); report "i=" & integer'image(i);
    i := k(1, 2.0); report "i=" & integer'image(i);
    i := k(1 + 1, 2 * 2); report "i=" & integer'image(i);
    b := k(1, 2) = k(1, 2.5); report "b=" & boolean'image(b);
    b := k(1 + 2, 3) > 1 + 1; report "b=" & boolean'image(b);
    i := k(s'length, s'length); report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: w3 a candidate whose parameter type is the generic type of the instance
-- TOOLS: accept
-- RUN: w3 i=2 i=1 i=2 b=false b=false
-- ROW: "i=" & integer'image(i) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @1 => std.standard.string attribute image
-- ROW: "i=" & integer'image(i) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @2 => std.standard.string attribute image
-- ROW: "i=" & integer'image(i) @3 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @3 => std.standard.string attribute image
-- ROW: "b=" & boolean'image(b) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @1 => std.standard.string attribute image
-- ROW: "b=" & boolean'image(b) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @2 => std.standard.string attribute image
-- ROW: f(1) @1 => std.standard.integer via work.gqi.f[2]
-- ROW: f(1.5) => std.standard.integer via work.gqi.f[1]
-- ROW: f(1 + 2) => std.standard.integer via work.gqi.f[2]
-- ROW: 1 + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: f(i) = f(1) + 1 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: f(i) => std.standard.integer via work.gqi.f[2]
-- ROW: f(1) + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: f(1) @2 => std.standard.integer via work.gqi.f[2]
-- ROW: f(2 * 3) > 1 + 1 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: f(2 * 3) => std.standard.integer via work.gqi.f[2]
-- ROW: 2 * 3 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
package gq is
  generic (type t);
  function f (x : t) return integer;
  function f (x : integer) return integer;
end package;
package body gq is
  function f (x : t) return integer is begin return 1; end;
  function f (x : integer) return integer is begin return 2; end;
end package body;
package gqi is new work.gq generic map (t => real);
use work.gqi.all;
entity w3 is end;
architecture t of w3 is
begin
  process
    variable i : integer;
    variable b : boolean;
  begin
    i := f(1); report "i=" & integer'image(i);
    i := f(1.5); report "i=" & integer'image(i);
    i := f(1 + 2); report "i=" & integer'image(i);
    b := f(i) = f(1) + 1; report "b=" & boolean'image(b);
    b := f(2 * 3) > 1 + 1; report "b=" & boolean'image(b);
    wait;
  end process;
end;

-- CASE: v3 universal operands of user functions, numeric_std and physical types
-- TOOLS: accept
-- RUN: v3 i=1 i=2 i=1 i=1
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: f(1 + 2) => std.standard.integer via work.v3(t).f[1]
-- ROW: 1 + 2 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @1 => std.standard.string attribute image
-- ROW: f(1.0 * 2.0) => std.standard.integer via work.v3(t).f[2]
-- ROW: 1.0 * 2.0 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 => std.standard.real (from universal_real)
-- ROW: 2.0 @1 => std.standard.real (from universal_real)
-- ROW: "i=" & integer'image(i) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @2 => std.standard.string attribute image
-- ROW: f(s'length) => std.standard.integer via work.v3(t).f[1]
-- ROW: s'length @1 => std.standard.integer (from universal_integer) attribute length
-- ROW: "i=" & integer'image(i) @3 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @3 => std.standard.string attribute image
-- ROW: f(2 ** 3) => std.standard.integer via work.v3(t).f[1]
-- ROW: 2 ** 3 @1 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @4 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @4 => std.standard.string attribute image
-- ROW: f(i + 1) + f(r * 2.0) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: f(i + 1) => std.standard.integer via work.v3(t).f[1]
-- ROW: i + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: f(r * 2.0) => std.standard.integer via work.v3(t).f[2]
-- ROW: r * 2.0 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 2.0 @2 => std.standard.real (from universal_real)
-- ROW: "i=" & integer'image(i) @5 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @5 => std.standard.string attribute image
-- ROW: m + 1 * 2 => work.v3(t).my_int via implicit "+" [work.v3(t).my_int, work.v3(t).my_int] of work.v3(t).my_int
-- ROW: 1 * 2 => work.v3(t).my_int via implicit "*" [work.v3(t).my_int, work.v3(t).my_int] of work.v3(t).my_int
-- ROW: 1 @4 => work.v3(t).my_int (from universal_integer)
-- ROW: 2 @4 => work.v3(t).my_int (from universal_integer)
-- ROW: "m=" & my_int'image(m) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: my_int'image(m) @1 => std.standard.string attribute image
-- ROW: my_int(1 + 2) + my_int'(3) => work.v3(t).my_int via implicit "+" [work.v3(t).my_int, work.v3(t).my_int] of work.v3(t).my_int
-- ROW: my_int(1 + 2) => work.v3(t).my_int conversion
-- ROW: 1 + 2 @2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: my_int'(3) => work.v3(t).my_int qualified
-- ROW: (3) => work.v3(t).my_int (from universal_integer)
-- ROW: 3 @2 => work.v3(t).my_int (from universal_integer)
-- ROW: "m=" & my_int'image(m) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: my_int'image(m) @2 => std.standard.string attribute image
-- ROW: a = 2 ** 3 - 1 => std.standard.boolean via ieee.numeric_std."="[5]
-- ROW: 2 ** 3 - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** 3 @2 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @6 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @1 => std.standard.string attribute image
-- ROW: a < 2 * 3 => std.standard.boolean via ieee.numeric_std."<"[5]
-- ROW: 2 * 3 @1 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @7 => std.standard.integer (from universal_integer)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @2 => std.standard.string attribute image
-- ROW: s'length > 2 * 3 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @2 => universal_integer attribute length
-- ROW: 2 * 3 @2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: "b=" & boolean'image(b) @3 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @3 => std.standard.string attribute image
-- ROW: i = s'length - 1 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'length - 1 @1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'length @3 => std.standard.integer (from universal_integer) attribute length
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @4 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @4 => std.standard.string attribute image
-- ROW: s'high = s'length - 1 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'high @1 => std.standard.integer attribute high
-- ROW: s'length - 1 @2 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'length @4 => std.standard.integer (from universal_integer) attribute length
-- ROW: 1 @8 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @5 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @5 => std.standard.string attribute image
-- ROW: 2 ** N > 7 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** N @1 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: "b=" & boolean'image(b) @6 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @6 => std.standard.string attribute image
-- ROW: N + 1 = 5 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: N + 1 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @9 => std.standard.integer (from universal_integer)
-- ROW: 5 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @7 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @7 => std.standard.string attribute image
-- ROW: 2.0 ** (-3) * real(i) => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 2.0 ** (-3) => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 @3 => std.standard.real (from universal_real)
-- ROW: -3 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: real(i) => std.standard.real conversion
-- ROW: MATH_PI * 2.0 * real(N) => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: MATH_PI * 2.0 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 2.0 @4 => std.standard.real (from universal_real)
-- ROW: real(N) => std.standard.real conversion
-- ROW: real(2 ** N) / 3.0 => std.standard.real via implicit "/" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(2 ** N) => std.standard.real conversion
-- ROW: 2 ** N @2 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 3.0 => std.standard.real (from universal_real)
-- ROW: ceil(log2(real(N + 1))) => std.standard.real via ieee.math_real.ceil
-- ROW: log2(real(N + 1)) => std.standard.real via ieee.math_real.log2
-- ROW: real(N + 1) => std.standard.real conversion
-- ROW: N + 1 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: (1 + 2) * 1 ns => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 1 + 2 @3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @11 => std.standard.integer (from universal_integer)
-- ROW: 2 @11 => std.standard.integer (from universal_integer)
-- ROW: 1 ns * (s'length - 1) => std.standard.time via implicit "*" [std.standard.time, std.standard.integer] of std.standard.time
-- ROW: s'length - 1 @3 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'length @5 => std.standard.integer (from universal_integer) attribute length
-- ROW: 1 @12 => std.standard.integer (from universal_integer)
-- ROW: (1 + 2) * (3 - 1) => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 + 2 @4 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @13 => std.standard.integer (from universal_integer)
-- ROW: 2 @12 => std.standard.integer (from universal_integer)
-- ROW: 3 - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: 1 @14 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @6 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @6 => std.standard.string attribute image
-- ROW: 10 ns / 1 ps * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 10 ns / 1 ps => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 2 @13 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @7 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @7 => std.standard.string attribute image
-- ROW: i mod 2 ** 4 => std.standard.integer via implicit "mod" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** 4 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @14 => std.standard.integer (from universal_integer)
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @8 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @8 => std.standard.string attribute image
-- ROW: abs(i - 2 * 3) => std.standard.integer via implicit "abs" [std.standard.integer] of std.standard.integer
-- ROW: i - 2 * 3 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 * 3 @3 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @15 => std.standard.integer (from universal_integer)
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @9 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) @9 => std.standard.string attribute image
-- ROW: s'length * 2 > i => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'length * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'length @6 => std.standard.integer (from universal_integer) attribute length
-- ROW: 2 @16 => std.standard.integer (from universal_integer)
-- ROW: "b=" & boolean'image(b) @8 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @8 => std.standard.string attribute image
-- ROW: s(s'high - 1) = '1' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: s(s'high - 1) => ieee.std_logic_1164.std_ulogic index
-- ROW: s'high - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'high @2 => std.standard.integer attribute high
-- ROW: 1 @15 => std.standard.integer (from universal_integer)
-- ROW: '1' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: "b=" & boolean'image(b) @9 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: boolean'image(b) @9 => std.standard.string attribute image
-- ROW: std_logic_vector(to_unsigned(2 ** N - 1, s'length)) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: to_unsigned(2 ** N - 1, s'length) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 2 ** N - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** N @3 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @17 => std.standard.integer (from universal_integer)
-- ROW: 1 @16 => std.standard.integer (from universal_integer)
-- ROW: s'length @7 => std.standard.integer (from universal_integer) attribute length
-- ROW: a + (2 * 3) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: 2 * 3 @4 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @18 => std.standard.integer (from universal_integer)
-- ROW: 3 @9 => std.standard.integer (from universal_integer)
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
entity v3 is end;
architecture t of v3 is
  function f (x : integer) return integer is begin return 1; end;
  function f (x : real) return integer is begin return 2; end;
  type my_int is range 0 to 100;
  signal a : unsigned(7 downto 0);
  signal s : std_logic_vector(7 downto 0);
  constant N : natural := 4;
begin
  process
    variable i : integer;
    variable m : my_int;
    variable r : real;
    variable b : boolean;
    variable t : time;
  begin
    i := f(1 + 2); report "i=" & integer'image(i);
    i := f(1.0 * 2.0); report "i=" & integer'image(i);
    i := f(s'length); report "i=" & integer'image(i);
    i := f(2 ** 3); report "i=" & integer'image(i);
    i := f(i + 1) + f(r * 2.0); report "i=" & integer'image(i);
    m := m + 1 * 2; report "m=" & my_int'image(m);
    m := my_int(1 + 2) + my_int'(3); report "m=" & my_int'image(m);
    b := a = 2 ** 3 - 1; report "b=" & boolean'image(b);
    b := a < 2 * 3; report "b=" & boolean'image(b);
    b := s'length > 2 * 3; report "b=" & boolean'image(b);
    b := i = s'length - 1; report "b=" & boolean'image(b);
    b := s'high = s'length - 1; report "b=" & boolean'image(b);
    b := 2 ** N > 7; report "b=" & boolean'image(b);
    b := N + 1 = 5; report "b=" & boolean'image(b);
    r := 2.0 ** (-3) * real(i);
    r := MATH_PI * 2.0 * real(N);
    r := real(2 ** N) / 3.0;
    r := ceil(log2(real(N + 1)));
    t := (1 + 2) * 1 ns;
    t := 1 ns * (s'length - 1);
    i := (1 + 2) * (3 - 1); report "i=" & integer'image(i);
    i := 10 ns / 1 ps * 2; report "i=" & integer'image(i);
    i := i mod 2 ** 4; report "i=" & integer'image(i);
    i := abs(i - 2 * 3); report "i=" & integer'image(i);
    b := s'length * 2 > i; report "b=" & boolean'image(b);
    b := s(s'high - 1) = '1'; report "b=" & boolean'image(b);
    s <= std_logic_vector(to_unsigned(2 ** N - 1, s'length));
    a <= a + (2 * 3);
    wait;
  end process;
end;

-- CASE: rb1 the bounds of a discrete range are universal when both can be; both tools evaluate them without overflow, which NVC also does in an INTEGER context, so the values do not show its choice (see d11)
-- TOOLS: accept
-- RUN: rb1 high=2147483647 k=2147483647
-- ROW: 0 to 2 ** n - 1 => std.standard.integer range
-- ROW: 2 ** n - 1 @1 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** n @1 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 ** n - 2 to 2 ** n - 1 => std.standard.integer range
-- ROW: 2 ** n - 2 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** n - 1 @2 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** n @3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
entity rb1 is end;
architecture t of rb1 is
  constant n : integer := 31;
  type arr is array (0 to 2 ** n - 1) of bit;
begin
  process
    variable k : integer;
  begin
    report "high=" & integer'image(arr'high);
    for i in 2 ** n - 2 to 2 ** n - 1 loop k := i; end loop;
    report "k=" & integer'image(k);
    wait;
  end process;
end;

-- CASE: rb2 type marks as discrete ranges of arrays, loops, generates and case choices
-- TOOLS: accept
-- RUN: rb2 v=3 len=3 hi=7
-- ROW: rail_t @1 => work.rb2(t).rail_t range
-- ROW: small @1 => std.standard.integer range
-- ROW: work.rb2_p.st => std.standard.integer range
-- ROW: rail_t @2 => work.rb2(t).rail_t range
-- ROW: rail_t @3 => work.rb2(t).rail_t range
-- ROW: i => work.rb2(t).rail_t
-- ROW: small @2 => std.standard.integer range
-- ROW: boolean => std.standard.boolean range
-- ROW: small @3 => std.standard.integer range
package rb2_p is
  subtype st is natural range 0 to 7;
end package;
entity rb2 is end;
architecture t of rb2 is
  type rail_t is (a, b, c);
  subtype small is integer range 0 to 3;
  type arr is array (rail_t) of bit;
  type arr2 is array (small) of bit;
  type arr3 is array (small range 1 to 2) of bit;
  type arr4 is array (work.rb2_p.st) of bit;
  signal s : arr;
begin
  g: for k in rail_t generate
  end generate;
  process
    variable v : integer;
  begin
    for i in rail_t loop
      s(i) <= '1';
    end loop;
    for j in small loop v := j; end loop;
    report "v=" & integer'image(v) & " len=" & integer'image(arr'length) & " hi=" & integer'image(arr4'high);
    for j in boolean loop end loop;
    case v is
      when small => null;
      when others => null;
    end case;
    wait;
  end process;
end;

-- CASE: rh1 an explicit MAXIMUM of numeric_std hides the predefined one of the array type
-- TOOLS: accept
-- RUN: rh1 m=4
-- ROW: maximum(a, b) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.maximum[1]
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity rh1 is end;
architecture t of rh1 is
  signal a : unsigned(3 downto 0) := "0011";
  signal b : unsigned(4 downto 0) := "00100";
begin
  process
    variable m : unsigned(4 downto 0);
  begin
    wait for 1 ns;
    m := maximum(a, b);
    report "m=" & integer'image(to_integer(m));
    wait;
  end process;
end;

-- CASE: ra1 candidates that convert the same operands as the call they tie with, through a user "=": both tools reject, typing defers
-- TOOLS: reject
-- LIMITATION: in the disputed family, deferred instead of diagnosed
-- DEFERRED: f((1 + 2 = 3), 4)
-- DEFERRED: 1 + 2 = 3
entity ra1 is end;
architecture t of ra1 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : my_int) return integer is begin return 1; end;
  function f (a : integer; b : integer) return integer is begin return 2; end;
  function f (a : integer; b : my_int) return integer is begin return 3; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f((1 + 2 = 3), 4);
    wait;
  end process;
end;

-- CASE: ra2 a candidate that leaves the relation universal against two that convert the same operands: both tools reject, typing defers
-- TOOLS: reject
-- LIMITATION: in the disputed family, deferred instead of diagnosed
-- DEFERRED: f(4, (1 + 2 = 3))
-- DEFERRED: 1 + 2 = 3
entity ra2 is end;
architecture t of ra2 is
  type my_int is range 0 to 100;
  function "=" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : boolean) return integer is begin return 1; end;
  function f (a : integer; b : boolean) return integer is begin return 2; end;
  function f (a : integer; b : integer) return integer is begin return 3; end;
  function f (a : my_int; b : integer) return integer is begin return 4; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f(4, (1 + 2 = 3));
    wait;
  end process;
end;


-- CASE: rv1 the characters of a string literal must be visible as literals of its element type
-- TOOLS: reject
-- ERROR: DT0318 "0101"
library ieee;
use ieee.numeric_std.all;
entity rv1 is end;
architecture t of rv1 is
  signal a : unsigned(3 downto 0);
  signal b : boolean;
begin
  b <= a = "0101";
end;

-- CASE: rv2 the characters of a bit string literal must be visible as literals of its element type
-- TOOLS: reject
-- ERROR: DT0318 x"5"
library ieee;
use ieee.numeric_std.all;
entity rv2 is end;
architecture t of rv2 is
  signal a : unsigned(3 downto 0);
  signal b : boolean;
begin
  b <= a = x"5";
end;

-- CASE: rv3 the characters of a string literal in a qualified expression must be visible
-- TOOLS: reject
-- ERROR: DT0318 "0101"
library ieee;
use ieee.numeric_std.all;
entity rv3 is end;
architecture t of rv3 is
  signal a : unsigned(3 downto 0);
  signal b : boolean;
begin
  b <= a = ieee.numeric_std.unsigned'("0101");
end;

-- CASE: rv4 character literals made visible one by one are enough for a string literal
-- TOOLS: accept
-- ROW: "0101" => ieee.numeric_std.unresolved_unsigned
library ieee;
use ieee.numeric_std.all;
use ieee.std_logic_1164.'0';
use ieee.std_logic_1164.'1';
entity rv4 is end;
architecture t of rv4 is
  signal a : unsigned(3 downto 0);
  signal b : boolean;
begin
  b <= a = "0101";
end;

-- CASE: rv5 a character visible as a literal of a user type and of CHARACTER, but not of the element type
-- TOOLS: reject
-- ERROR: DT0318 "ab"
package rv5p is
  type e is ('a', 'b');
  type ea is array (natural range <>) of e;
end;
package rv5u is
  type t is ('a', 'q');
end;
use work.rv5u.all;
entity rv5 is end;
architecture t of rv5 is
  constant c : work.rv5p.ea := "ab";
begin
end;

-- CASE: rm1 a user "+" returning my_int against the predefined INTEGER "+", both fitting the call: both tools reject, typing defers
-- TOOLS: reject
-- LIMITATION: in the disputed family, deferred instead of diagnosed
-- DEFERRED: f(1 + 2)
-- DEFERRED: 1 + 2
entity rm1 is end;
architecture t of rm1 is
  type my_int is range 0 to 100;
  function "+" (l, r : integer) return my_int is begin return 8; end;
  function f (a : my_int) return integer is begin return 1; end;
  function f (a : integer) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f(1 + 2);
    wait;
  end process;
end;

-- CASE: rm2 a user "+" returning my_int with three candidates: both tools reject, typing defers
-- TOOLS: reject
-- LIMITATION: in the disputed family, deferred instead of diagnosed
-- DEFERRED: f((1 + 2), (1 < 2))
-- DEFERRED: 1 + 2
entity rm2 is end;
architecture t of rm2 is
  type my_int is range 0 to 100;
  function "+" (l, r : integer) return my_int is begin return 8; end;
  function f (a : my_int; b : boolean) return integer is begin return 1; end;
  function f (a : integer; b : integer) return integer is begin return 2; end;
  function f (a : integer; b : boolean) return integer is begin return 3; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f((1 + 2), (1 < 2));
    wait;
  end process;
end;

-- CASE: rm3 a user "<" returning INTEGER and an attribute argument: both tools reject, typing defers
-- TOOLS: reject
-- LIMITATION: in the disputed family, deferred instead of diagnosed
-- DEFERRED: f((1 < 2), s'length)
-- DEFERRED: s'length
entity rm3 is end;
architecture t of rm3 is
  type my_int is range 0 to 100;
  constant s : bit_vector(0 to 3) := "0000";
  function "<" (l, r : integer) return integer is begin return 7; end;
  function f (a : boolean; b : my_int) return integer is begin return 1; end;
  function f (a : integer; b : my_int) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f((1 < 2), s'length);
    wait;
  end process;
end;

-- CASE: rp1 an attribute value to the power of a literal, converted: the exponent converts in every interpretation
-- TOOLS: accept
-- RUN: rp1 i=16
-- ROW: integer(v'length ** 2) => std.standard.integer conversion
-- ROW: v'length ** 2 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
entity rp1 is end;
architecture t of rp1 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    i := integer(v'length ** 2);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rp2 an attribute value to the power of a literal, converted to REAL
-- TOOLS: accept
-- RUN: rp2 i=16
-- ROW: real(v'length ** 2) => std.standard.real conversion
entity rp2 is end;
architecture t of rp2 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    r := real(v'length ** 2); i := integer(r);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rp3 a literal to the power of an attribute value, converted
-- TOOLS: accept
-- RUN: rp3 i=16
-- ROW: integer(2 ** v'length) => std.standard.integer conversion
-- ROW: 2 ** v'length => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
entity rp3 is end;
architecture t of rp3 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    i := integer(2 ** v'length);
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rp4 an attribute value to the power of a literal in a relation
-- TOOLS: accept
-- RUN: rp4 i=1
-- ROW: v'length ** 2 = 16 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: v'length ** 2 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
entity rp4 is end;
architecture t of rp4 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    if v'length ** 2 = 16 then i := 1; end if;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rp5 a converted power of an attribute value as the argument of an overloaded call
-- TOOLS: accept
-- RUN: rp5 i=1
-- ROW: f(integer(v'length ** 2)) => std.standard.integer via work.rp5(t).f[1]
entity rp5 is end;
architecture t of rp5 is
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
    i := f(integer(v'length ** 2));
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rq1 a physical quotient as a loop bound: the range is INTEGER
-- TOOLS: accept
-- RUN: rq1 i=10
-- ROW: 0 to k / u => std.standard.integer range
-- ROW: k / u => std.standard.integer (from universal_integer) via implicit "/" [work.rq1(t).my_phys, work.rq1(t).my_phys] of work.rq1(t).my_phys
entity rq1 is end;
architecture t of rq1 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    for q in 0 to k / u loop i := q; end loop;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rq2 a physical quotient of TIME as a loop bound
-- TOOLS: accept
-- RUN: rq2 i=3
-- ROW: 1 ns / 1 ns to 3 => std.standard.integer range
-- ROW: 1 ns / 1 ns => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
entity rq2 is end;
architecture t of rq2 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    for q in 1 ns / 1 ns to 3 loop i := q; end loop;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rc1 an INTEGER choice of an attribute value as the selector
-- TOOLS: accept
-- RUN: rc1 i=2
-- ROW: v'high => std.standard.integer attribute high
entity rc1 is end;
architecture t of rc1 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    case v'length is when v'high => i := 1; when others => i := 2; end case;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: rc2 an INTEGER choice of a universal operator expression as the selector
-- TOOLS: reject
-- ERROR: DT0302 v'high
entity rc2 is end;
architecture t of rc2 is
  type my_int is range 0 to 100;
  type my_phys is range 0 to 1000 units u; k = 10 u; end units;
  type e is (ea, eb, ec);
  constant v : bit_vector(0 to 3) := "0000";
begin
  process
    variable i : integer := 0;
    variable r : real;
  begin
    case 2 ** 2 is when v'high => i := 1; when others => i := 2; end case;
    report "i=" & integer'image(i);
    wait;
  end process;
end;

-- CASE: ru1 a declared unary "-" returning a user integer type against the predefined one, both fitting the call
-- TOOLS: reject
-- ERROR: DT0305 -1
entity ru1 is end;
architecture t of ru1 is
  type my_int is range 0 to 100;
  function "-" (x : integer) return my_int is begin return 5; end;
  function f (a : integer) return integer is begin return 1; end;
  function f (a : my_int) return integer is begin return 2; end;
begin
  process
    variable i : integer := 0;
  begin
    i := f(-1);
    wait;
  end process;
end;
