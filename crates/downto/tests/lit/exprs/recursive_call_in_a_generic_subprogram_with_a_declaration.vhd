-- An uninstantiated subprogram may be called within its own body (LRM 4.2.1).
-- The declaration and the body each list the generics (LRM 4.10), and in the
-- body a type mark denotes the generic listed there. So a recursive call has
-- the types of the body, also where the subprogram has a separate declaration:
-- for functions and procedures, a generic result type, a generic package as
-- prefix of the mark, a method of a protected type, an expanded name, a call in
-- a subprogram declared in the body, and two that each instantiate the other
-- (LRM 4.4).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: g(x, n - 1) : std.standard.integer via work.e(a).g
-- CHECK: f(x => x, n => k) : std.standard.integer via work.q(body).f[1]
-- CHECK: f('1', k) : std.standard.integer via work.q.f[2]
-- CHECK: f(y, n - 1) : std.standard.integer via work.q(body).f[1]
-- CHECK: work.q.f(x, n - 1) : std.standard.integer via work.q(body).f[1]
-- CHECK: p(x, n - 1) : procedure via work.q(body).p
-- CHECK: same(same(x, 0), n - 1) : work.q(body).same.t via work.q(body).same
-- CHECK: viapack(p.hi, n - 1) : work.q(body).viapack.p.t via work.q(body).viapack
-- CHECK: odd_t(x, n - 1) : std.standard.boolean via work.q(body).even.odd_t
-- CHECK: even(x, n - 1) : std.standard.boolean via work.q(body).even
-- CHECK: even_t(x, n - 1) : std.standard.boolean via work.q(body).odd.even_t
-- CHECK: odd(x, n - 1) : std.standard.boolean via work.q(body).odd
-- CHECK: m(x, n - 1) : std.standard.integer via work.q(body).prot.m
-- CHECK: mp(x, n - 1) : procedure via work.q(body).prot.mp
-- FILE: t.vhd
package h is
  generic (n : integer);
  type t is (lo, hi);
end package;
package q is
  function f generic (type t) parameter (x : t; n : natural) return integer;
  function f (x : bit; n : natural) return integer;
  procedure p generic (type t) parameter (x : in t; n : in natural);
  function same generic (type t) parameter (x : t; n : natural) return t;
  function viapack generic (package p is new work.h generic map (<>)) parameter (y : p.t; n : natural) return p.t;
  function even generic (type t) parameter (x : t; n : natural) return boolean;
  function odd generic (type t) parameter (x : t; n : natural) return boolean;
  type prot is protected
    impure function m generic (type t) parameter (x : t; n : natural) return integer;
    procedure mp generic (type t) parameter (x : in t; n : in natural);
  end protected;
end package;
package body q is
  function f generic (type t) parameter (x : t; n : natural) return integer is
    function inner (k : natural) return integer is
    begin
      return f(x => x, n => k) + f('1', k);
    end function;
    constant y : t := x;
  begin
    if n = 0 then return 1; end if;
    return 10 + f(y, n - 1) + work.q.f(x, n - 1) + inner(n - 1);
  end function;
  function f (x : bit; n : natural) return integer is
  begin
    return n;
  end function;
  procedure p generic (type t) parameter (x : in t; n : in natural) is
  begin
    if n > 0 then p(x, n - 1); end if;
  end procedure;
  function same generic (type t) parameter (x : t; n : natural) return t is
    variable v : t := same(x, 0);
  begin
    if n = 0 then return x; end if;
    return same(same(x, 0), n - 1);
  end function;
  function viapack generic (package p is new work.h generic map (<>)) parameter (y : p.t; n : natural) return p.t is
  begin
    if n = 0 then return y; end if;
    return viapack(p.hi, n - 1);
  end function;
  function even generic (type t) parameter (x : t; n : natural) return boolean is
    function odd_t is new odd generic map (t => t);
  begin
    return n = 0 or odd_t(x, n - 1) or even(x, n - 1);
  end function;
  function odd generic (type t) parameter (x : t; n : natural) return boolean is
    function even_t is new even generic map (t => t);
  begin
    return n /= 0 and even_t(x, n - 1) and odd(x, n - 1);
  end function;
  type prot is protected body
    impure function m generic (type t) parameter (x : t; n : natural) return integer is
    begin
      if n = 0 then return 1; end if;
      return m(x, n - 1);
    end function;
    procedure mp generic (type t) parameter (x : in t; n : in natural) is
    begin
      if n > 0 then mp(x, n - 1); end if;
    end procedure;
  end protected body;
end package body;
entity e is
end entity;
architecture a of e is
  function g generic (type t) parameter (x : t; n : natural) return integer;
  function g generic (type t) parameter (x : t; n : natural) return integer is
  begin
    if n = 0 then return 1; end if;
    return 10 + g(x, n - 1);
  end function;
begin
end architecture;
