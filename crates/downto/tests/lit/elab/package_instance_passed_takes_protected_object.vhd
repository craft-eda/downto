-- A call through a package instance passed to another design entity runs in
-- the block that declares the instance, on the protected object that the
-- caller passes: the object is passed by reference (LRM 4.2.2.2), and what
-- the methods called there change is seen by the caller (LRM 5.6.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s: work.leaf(a)
-- CHECK: constant c1 : integer = 46
-- CHECK: constant c2 : integer = 46534643
-- CHECK: i: work.inner(a)
-- CHECK: constant c3 : integer = 43
-- CHECK-NOT: DT0
-- FILE: t.vhd
package pt is
  type cnt is protected
    procedure inc (n : integer);
    impure function get return integer;
  end protected;
end package;
package body pt is
  type cnt is protected body
    variable m : integer := 40;
    procedure inc (n : integer) is
    begin
      m := m + n;
    end procedure;
    impure function get return integer is
    begin
      return m;
    end function;
  end protected body;
end package body;
use work.pt.all;
package h is
  generic (procedure pp (variable c : inout cnt));
  procedure bump (variable c : inout cnt);
end package;
package body h is
  procedure bump (variable c : inout cnt) is
  begin
    pp(c);
  end procedure;
end package body;
use work.pt.all;
entity inner is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of inner is
  impure function u return integer is
    variable c : cnt;
  begin
    p.bump(c);
    return c.get;
  end function;
  constant c3 : integer := u;
begin
end architecture;
use work.pt.all;
entity leaf is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of leaf is
  impure function u1 return integer is
    variable c : cnt;
  begin
    p.bump(c);
    p.bump(c);
    return c.get;
  end function;
  -- Two objects, and one created after a call returned.
  impure function u2 return integer is
    variable c, d : cnt;
    impure function once return integer is
      variable e : cnt;
    begin
      p.bump(e);
      p.bump(e);
      return e.get;
    end function;
    variable n : integer;
  begin
    p.bump(d);
    c.inc(10);
    n := once;
    p.bump(c);
    return n * 1000000 + c.get * 10000 + once * 100 + d.get;
  end function;
  constant c1 : integer := u1;
  constant c2 : integer := u2;
begin
  i : entity work.inner generic map (p => p);
end architecture;
use work.pt.all;
entity top is
end entity;
architecture a of top is
  constant step : integer := 3;
  procedure ps (variable c : inout cnt) is
    variable own : cnt;
  begin
    own.inc(step);
    c.inc(own.get - 40);
  end procedure;
  package ls is new work.h generic map (pp => ps);
begin
  s : entity work.leaf generic map (p => ls);
end architecture;
