-- The rule of LRM 10.2 by the form of a name of a signal: an indexed name
-- gives its longest static prefix and what every expression in the name
-- gives, those in its prefixes and in a slice there included; a slice name
-- its longest static prefix and what its own discrete range gives; a
-- selected name its longest static prefix alone. So the signals in the
-- index expressions of the prefix of a slice or selected name are left out:
-- slice waits on m and hi but not i, element on r but not k, and nested on
-- n but not i, as its first index is a selected name. The rule has no form
-- for a name of another object or of the result of a call; downto applies it
-- to the expressions in one all the same: object, call. The set of `all`
-- is that of the same rule (11.3).
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK:   indexed: assignment
-- CHECK-NEXT:     sensitivity m, i, j
-- CHECK:   through_record: assignment
-- CHECK-NEXT:     sensitivity r, k, j
-- CHECK:   three: assignment
-- CHECK-NEXT:     sensitivity g, i, j, k
-- CHECK:   static_end: assignment
-- CHECK-NEXT:     sensitivity g(2), i
-- CHECK:   nested: assignment
-- CHECK-NEXT:     sensitivity m, n, j
-- CHECK:   sliced: assignment
-- CHECK-NEXT:     sensitivity m(1), lo, hi, j
-- CHECK:   slice: assignment
-- CHECK-NEXT:     sensitivity m, hi
-- CHECK:   slice_of_subtype: assignment
-- CHECK-NEXT:     sensitivity v, hi
-- CHECK:   slice_of_element: assignment
-- CHECK-NEXT:     sensitivity r, hi
-- CHECK:   element: assignment
-- CHECK-NEXT:     sensitivity r
-- CHECK-NEXT:     drives
-- CHECK:   object: assignment
-- CHECK-NEXT:     sensitivity k, j
-- CHECK:   call: assignment
-- CHECK-NEXT:     sensitivity i, j
-- CHECK:   every: process
-- CHECK-NEXT:     sensitivity all: m, i, j, r, k
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  subtype index is integer range 0 to 3;
  type vec is array (index) of bit_vector(index);
  type grid is array (index) of vec;
  type rec is record
    v : index;
    w : bit_vector(index);
  end record;
  type recs is array (index) of rec;
  constant c : recs := (others => (0, "0000"));
  function f(x : index) return bit_vector is
  begin
    return "0000";
  end function;
  signal m : vec;
  signal g : grid;
  signal r : recs;
  signal v : bit_vector(index);
  signal n : recs;
  signal i, j, k, lo, hi : index;
  signal y : bit_vector(0 to 7);
  signal z0, z1, z2 : bit_vector(index);
  signal q : index;
  signal x : bit_vector(0 to 1);
begin
  indexed : y(0) <= m(i)(j);
  through_record : y(1) <= r(k).w(j);
  three : y(2) <= g(i)(j)(k);
  static_end : y(3) <= g(2)(i)(1);
  nested : y(4) <= m(n(i).v)(j);
  sliced : y(5) <= m(1)(lo to hi)(j);
  slice : z0 <= m(i)(0 to hi);
  slice_of_subtype : z1 <= v(integer range 0 to hi);
  slice_of_element : z2 <= r(k).w(0 to hi);
  element : q <= r(k).v;
  object : y(6) <= c(k).w(j);
  call : y(7) <= f(i)(j);
  every : process (all) is
  begin
    x(0) <= m(i)(j);
    x(1) <= r(k).w(j);
  end process;
end architecture;
