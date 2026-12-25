-- Overloaded functions are told apart by their signature: three resolution
-- functions of one name, and two whose first parameters agree. Seen through
-- a package instance a function keeps the signature the uninstantiated
-- package gives it, as both generic types have one actual here; the path
-- goes through the instance, also for a generic package declared within a
-- package (DS-3, LRM 4.5.3, 4.9, 12.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: port a : in type {{[0-9]+}}, resolved by work.p.rf[std.standard.bit_vector return std.standard.bit] at
-- CHECK-NEXT: port b : in type {{[0-9]+}}, resolved by work.p.rf[std.standard.boolean_vector return std.standard.boolean] at
-- CHECK-NEXT: port c : in type {{[0-9]+}}, resolved by work.p.rf[std.standard.integer_vector return std.standard.integer] at
-- CHECK-NEXT: port d : in type {{[0-9]+}}, resolved by work.p.i1.pick[work.p.inner.v1 return work.p.inner.t1] at
-- CHECK-NEXT: port e : in type {{[0-9]+}}, resolved by work.p.i1.pick[work.p.inner.v2 return work.p.inner.t2] at
-- FILE: t.vhd
package p is
  function rf (v : bit_vector) return bit;
  function rf (v : boolean_vector) return boolean;
  function rf (v : integer_vector; n : natural) return integer;
  function rf (v : integer_vector) return integer;
  package inner is
    generic (
      type t1;
      type t2);
    type v1 is array (natural range <>) of t1;
    type v2 is array (natural range <>) of t2;
    function pick (v : v1) return t1;
    function pick (v : v2) return t2;
    subtype r1 is pick t1;
    subtype r2 is pick t2;
  end package;
  package i1 is new inner generic map (t1 => bit, t2 => bit);
end package;
entity top is
  port (
    a : in work.p.rf bit;
    b : in work.p.rf boolean;
    c : in work.p.rf integer;
    d : in work.p.i1.r1;
    e : in work.p.i1.r2);
end entity;
architecture rtl of top is
begin
end architecture;
