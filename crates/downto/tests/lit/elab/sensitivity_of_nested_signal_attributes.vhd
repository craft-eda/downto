-- The attributes 'DELAYED, 'STABLE, 'QUIET and 'TRANSACTION denote signals
-- (LRM 16.2.4), and their names are static names of signals when their
-- prefixes are (8.1). An attribute name of one gives the longest static
-- prefix of its own name (10.2), however many attributes it nests, and
-- nothing for the expression after the attribute: w is not in the set of
-- length. An element or slice of the signal gives its own, and an indexed
-- name what every expression in it gives, that after the attribute among
-- them: w and i in dynamic. Any other attribute gives what its prefix gives.
-- The dump leaves out the expression after an attribute.
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK:   delayed: assignment
-- CHECK-NEXT:     sensitivity s'delayed'delayed
-- CHECK:   stable: assignment
-- CHECK-NEXT:     sensitivity s'delayed'stable
-- CHECK:   event: assignment
-- CHECK-NEXT:     sensitivity s'transaction'delayed'quiet
-- CHECK:   element: assignment
-- CHECK-NEXT:     sensitivity v'delayed(2)
-- CHECK:   dynamic: assignment
-- CHECK-NEXT:     sensitivity v'delayed, w, i
-- CHECK:   length: assignment
-- CHECK-NEXT:     sensitivity s'delayed
-- CHECK-NEXT:     drives
-- CHECK:   parts: assignment
-- CHECK-NEXT:     sensitivity r(1).w'delayed(1 to 2)'delayed(2)'stable
-- CHECK:   record_element: assignment
-- CHECK-NEXT:     sensitivity r'delayed(1).w(3)
-- CHECK:   null_slice: assignment
-- CHECK-NEXT:     sensitivity v'delayed(1 to 0)
-- CHECK:   aliased: assignment
-- CHECK-NEXT:     sensitivity al'delayed'delayed(0)
-- CHECK:   listed: process
-- CHECK-NEXT:     sensitivity s'delayed'delayed, v'delayed'delayed(1)
-- CHECK:   every: process
-- CHECK-NEXT:     sensitivity all: s'delayed'delayed, v'delayed'delayed, i
-- CHECK:   asserted: assertion
-- CHECK-NEXT:     sensitivity s'delayed'stable
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type rec is record
    v : bit;
    w : bit_vector(0 to 3);
  end record;
  type recs is array (0 to 3) of rec;
  signal s : bit;
  signal v, w : bit_vector(0 to 3);
  signal r : recs;
  signal i : integer range 0 to 3;
  alias al : bit_vector(1 downto 0) is v(1 to 2);
  signal y : bit_vector(0 to 7);
  signal b : boolean_vector(0 to 3);
  signal n : bit_vector(1 to 0);
begin
  delayed : y(0) <= s'delayed(1 ns)'delayed(1 ns);
  stable : b(0) <= s'delayed(1 ns)'stable(1 ns);
  event : b(1) <= s'transaction'delayed'quiet(1 ns)'event;
  element : y(1) <= v'delayed(1 ns)(2);
  dynamic : y(2) <= v'delayed(w'length * 1 ns)(i);
  length : y(7) <= s'delayed(w'length * 1 ns);
  parts : b(2) <= r(1).w'delayed(1 ns)(1 to 2)'delayed(1 ns)(2)'stable;
  record_element : y(3) <= r'delayed(1 ns)(1).w(3);
  null_slice : n <= v'delayed(1 ns)(1 to 0);
  aliased : y(4) <= al'delayed'delayed(1 ns)(0);
  listed : process (s'delayed(1 ns)'delayed, v'delayed'delayed(0 ns)(1)) is
  begin
  end process;
  every : process (all) is
  begin
    y(5) <= s'delayed(1 ns)'delayed(1 ns);
    y(6) <= v'delayed(1 ns)'delayed(1 ns)(i);
  end process;
  asserted : assert s'delayed(1 ns)'stable(1 ns);
end architecture;
