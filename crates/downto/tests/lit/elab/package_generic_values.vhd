-- A generic package denotes the instance its actual names (LRM 6.5.5,
-- 14.3.3.5), with the values that instance has where it is declared
-- (14.4.2.9): in a design entity, in the instances it declares and passes
-- on, in one that instantiates itself, whose own instance p2 has another
-- value on each level, and in a block statement.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic w : positive = 4
-- CHECK-NEXT:   signal x : arr
-- CHECK-NEXT:   signal y : w_t
-- CHECK-NEXT:   u: work.mid(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : natural = 1
-- CHECK-NEXT:     port a : in w_t
-- CHECK-NEXT:     port b : in arr
-- CHECK-NEXT:     signal m1 : bit_vector(0 to 14)
-- CHECK-NEXT:     signal m2 : bit_vector(0 to 16)
-- CHECK-NEXT:     signal m3 : z_t
-- CHECK-NEXT:     signal m4 : e_t
-- CHECK-NEXT:     signal m5 : q_t
-- CHECK-NEXT:     signal m6 : bit_vector(0 to 23)
-- CHECK-NEXT:     u: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       port a : in q_t
-- CHECK-NEXT:       signal l1 : bit_vector(0 to 8)
-- CHECK-NEXT:       signal l2 : bit_vector(0 to 23)
-- CHECK-NEXT:     r: if generate, alternative 1
-- CHECK-NEXT:       rr: work.mid(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic d : natural = 0
-- CHECK-NEXT:         port a : in bit_vector(4 downto 0)
-- CHECK-NEXT:         port b : in arr
-- CHECK-NEXT:         signal m1 : bit_vector(0 to 15)
-- CHECK-NEXT:         signal m2 : bit_vector(0 to 17)
-- CHECK-NEXT:         signal m3 : z_t
-- CHECK-NEXT:         signal m4 : e_t
-- CHECK-NEXT:         signal m5 : q_t
-- CHECK-NEXT:         signal m6 : bit_vector(0 to 26)
-- CHECK-NEXT:         u: work.leaf(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           port a : in q_t
-- CHECK-NEXT:           signal l1 : bit_vector(0 to 10)
-- CHECK-NEXT:           signal l2 : bit_vector(0 to 26)
-- CHECK-NEXT:         r: if generate, no block
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     signal s1 : w_t
-- CHECK-NEXT:     signal s2 : bit_vector(0 to 17)
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       signal s3 : z_t
-- CHECK-NEXT:       signal s4 : bit_vector(0 to 16)
-- CHECK-NEXT:     pr: process
-- CHECK-NEXT:       variable v : bit_vector(0 to 15)
-- CHECK-NEXT:       variable w : w_t
-- CHECK-NEXT:       variable z : bit_vector(0 to 16)
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     signal s1 : w_t
-- CHECK-NEXT:     signal s2 : bit_vector(0 to 19)
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       signal s3 : z_t
-- CHECK-NEXT:       signal s4 : bit_vector(0 to 17)
-- CHECK-NEXT:     pr: process
-- CHECK-NEXT:       variable v : bit_vector(0 to 16)
-- CHECK-NEXT:       variable w : w_t
-- CHECK-NEXT:       variable z : bit_vector(0 to 17)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (W : natural; type t; Z : natural := W + 1);
  constant K : natural;
  subtype w_t is bit_vector(W - 1 downto 0);
  subtype z_t is bit_vector(Z - 1 downto 0);
  type arr is array (0 to W) of t;
  function f(n : natural) return natural;
end package;
package body g is
  constant K : natural := W + 10;
  constant M : natural := K + 1;
  function f(n : natural) return natural is begin return n + M; end function;
end package body;
package h is
  generic (package p is new work.g generic map (<>));
  constant Q : natural := p.W * 2;
  subtype q_t is p.w_t;
  function r return natural;
end package;
package body h is
  function r return natural is begin return p.f(Q); end function;
end package body;

use work.all;
entity leaf is
  generic (package P is new work.h generic map (<>));
  port (a : in P.q_t);
end entity;
architecture a of leaf is
  signal l1 : bit_vector(0 to P.Q);
  signal l2 : bit_vector(0 to P.r);
begin
end architecture;

entity mid is
  generic (package P is new work.g generic map (<>); D : natural := 1);
  port (a : in P.w_t; b : in P.arr);
end entity;
architecture a of mid is
  signal m1 : bit_vector(0 to P.K);
  signal m2 : bit_vector(0 to P.f(1));
  signal m3 : P.z_t;
  signal m4 : P.t;
  package hh is new work.h generic map (p => P);
  signal m5 : hh.q_t;
  signal m6 : bit_vector(0 to hh.r);
  package P2 is new work.g generic map (W => P.W + 1, t => P.t);
begin
  u : entity work.leaf generic map (P => hh) port map (a => a);
  r : if D > 0 generate
    rr : entity work.mid generic map (P => P2, D => D - 1) port map (a => (others => '0'), b => (others => (others => '0')));
  end generate;
end architecture;

entity top is
  generic (W : positive := 4);
end entity;
architecture a of top is
  subtype e_t is bit_vector(W * 2 downto 1);
  package p is new work.g generic map (W => W, t => e_t);
  signal x : p.arr;
  signal y : p.w_t;
begin
  u : entity work.mid generic map (P => p) port map (a => y, b => x);
  g : for i in 1 to 2 generate
    package q is new work.g generic map (W => W + i, t => e_t);
    signal s1 : q.w_t;
    signal s2 : bit_vector(0 to q.f(i));
  begin
    b : block
      generic (package P is new work.g generic map (<>));
      generic map (P => q);
      signal s3 : P.z_t;
      signal s4 : bit_vector(0 to P.f(0));
    begin
    end block;
    pr : process is
      variable v : bit_vector(0 to q.K);
      package pq is new work.g generic map (W => q.W, t => bit);
      variable w : pq.w_t;
      variable z : bit_vector(0 to pq.f(0));
    begin wait; end process;
  end generate;
end architecture;
