-- In the body of a generic subprogram, a subprogram with the same designator and
-- the same parameter and result types is a homograph of it and hides it (LRM
-- 4.5.1, 12.3). The generics that the body lists are those of the declaration
-- (LRM 4.10), so this holds for parameters and results of a generic type or of a
-- type of a generic package, at any depth, for procedures and for operators.
-- One with another parameter type is an overload and hides nothing.
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK: constant c1 : integer = 9
-- CHECK-NEXT: constant c2 : integer = 8
-- CHECK-NEXT: constant c3 : integer = 14
-- CHECK-NEXT: constant c4 : integer = 7
-- CHECK-NEXT: constant c5 : integer = 6
-- CHECK-NEXT: constant c6 : boolean = true
-- CHECK-NEXT: constant c7 : integer = 5
-- CHECK-NOT: error
-- FILE: t.vhd
package h is
  generic (n : integer);
  type t is (lo, hi);
end package;
package h1 is new work.h generic map (n => 1);
entity e is
end entity;
architecture a of e is
  function plain generic (type t) parameter (x : t) return integer;
  function plain generic (type t) parameter (x : t) return integer is
    function plain (x : t) return integer is begin return 9; end function;
  begin
    return plain(x);
  end function;

  function deep generic (type t) parameter (x : t) return integer;
  function deep generic (type t) parameter (x : t) return integer is
    function outer (y : t) return integer is
      function deep (x : t) return integer is begin return 8; end function;
    begin
      return deep(y);
    end function;
  begin
    return outer(x);
  end function;

  function result generic (type t) parameter (x, y : t) return t;
  function result generic (type t) parameter (x, y : t) return t is
    function result (x, y : t) return t is begin return y; end function;
  begin
    return result(x, y);
  end function;

  function prefix generic (package g is new work.h generic map (<>)) parameter (x : g.t) return integer;
  function prefix generic (package g is new work.h generic map (<>)) parameter (x : g.t) return integer is
    function prefix (x : g.t) return integer is begin return 7; end function;
  begin
    return prefix(x);
  end function;

  procedure proc generic (type t) parameter (x : in t; variable y : out integer);
  procedure proc generic (type t) parameter (x : in t; variable y : out integer) is
    procedure proc (x : in t; variable y : out integer) is begin y := 6; end procedure;
  begin
    proc(x, y);
  end procedure;

  function equal generic (type t) parameter (x, y : t) return boolean;
  function equal generic (type t) parameter (x, y : t) return boolean is
    function "=" (x, y : t) return boolean is begin return true; end function;
  begin
    return x = y;
  end function;

  function overload generic (type t) parameter (x : t; n : natural) return integer;
  function overload generic (type t) parameter (x : t; n : natural) return integer is
    function overload (x : boolean; n : natural) return integer is begin return 5; end function;
  begin
    if n > 0 then
      return overload(x, n - 1);
    end if;
    return overload(true, n);
  end function;

  function plain_bit is new plain generic map (t => bit);
  function deep_bit is new deep generic map (t => bit);
  function result_integer is new result generic map (t => integer);
  function prefix_h1 is new prefix generic map (g => work.h1);
  procedure proc_bit is new proc generic map (t => bit);
  function equal_bit is new equal generic map (t => bit);
  function overload_bit is new overload generic map (t => bit);
  function value return integer is
    variable v : integer;
  begin
    proc_bit('1', v);
    return v;
  end function;
  constant c1 : integer := plain_bit('1');
  constant c2 : integer := deep_bit('1');
  constant c3 : integer := result_integer(13, 14);
  constant c4 : integer := prefix_h1(work.h1.hi);
  constant c5 : integer := value;
  constant c6 : boolean := equal_bit('1', '0');
  constant c7 : integer := overload_bit('1', 0);
begin
end architecture;
