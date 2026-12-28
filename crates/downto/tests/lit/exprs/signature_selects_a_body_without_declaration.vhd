-- A signature selects among all visible overloads, those declared by their body
-- alone included, whatever the names of their parameters are (LRM 4.2, 4.5.3):
-- in an attribute specification (LRM 7.2), an attribute name (LRM 8.6) and an
-- alias (LRM 6.6.3). A resolution function is found the same way (LRM 4.6), and
-- type marks can be attribute names (LRM 6.3).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK-NOT: error
-- CHECK: f [integer return integer]'note : std.standard.string attribute note
-- CHECK: g(3) : std.standard.integer via work.e(a).f[2]
-- CHECK: z('1') : std.standard.integer via work.e(a).z[2]
-- CHECK: z(l1) : std.standard.integer via work.e(a).z[1]
-- CHECK: h(work.p2.three) : std.standard.integer via work.q(body).f
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  type t is (one, two);
end package;
package p2 is
  type t is (three, four);
end package;
package q is
  function f (x : work.p1.t) return integer;
end package;
package body q is
  function f (x : work.p2.t) return integer is begin return 2; end function;
  function f (x : work.p1.t) return integer is begin return 1; end function;
  alias h is f [work.p2.t return integer];
  constant k : integer := h(work.p2.three);
end package body;
entity e is
end entity;
architecture a of e is
  function f (x : bit) return integer;
  function f (x : integer) return integer is begin return 2; end function;
  function f (x : bit) return integer is begin return 1; end function;
  attribute note : string;
  attribute note of f [integer return integer] : function is "x";
  constant c : string := f [integer return integer]'note;
  alias g is f [integer return integer];
  constant v : integer := g(3);
  type u is (l1, l2);
  type us is array (natural range <>) of u;
  function res (x : us) return u;
  function res (x : bit_vector) return bit is begin return '0'; end function;
  function res (x : us) return u is begin return l1; end function;
  subtype rb is res bit;
  subtype ru is res u;
  constant b : bit := '0';
  constant l : u := l1;
  function z (x : l'subtype) return integer;
  function z (x : b'subtype) return integer is begin return 1; end function;
  function z (x : l'subtype) return integer is begin return 2; end function;
  constant c1 : integer := z('1');
  constant c2 : integer := z(l1);
begin
end architecture;
