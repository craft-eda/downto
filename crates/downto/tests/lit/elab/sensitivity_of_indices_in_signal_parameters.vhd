-- The set of `all` takes in the signals the subprograms of the process read
-- without the members of their formal signal parameters (LRM 11.3). The
-- expressions of an indexed name of such a parameter are no members of it,
-- so the signals in all of them belong to the set by the rule of 10.2: i, k
-- and j. Of a slice name only those of its own range do, and of a selected
-- name none: neither n1 nor n2 is in it.
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK:     sensitivity all: s, c, i, j, k, hi
-- CHECK-NEXT:     variable
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  subtype index is integer range 0 to 3;
  type vec is array (index) of bit_vector(index);
  type rec is record
    v : bit;
    w : bit_vector(index);
  end record;
  type recs is array (index) of rec;
  signal s : vec;
  signal c : recs;
  signal i, j, k, hi, n1, n2 : index;
begin
  process (all)
    variable d : bit;
    procedure p(signal q : in vec; signal r : in recs) is
      variable b : bit;
      variable w : bit_vector(index);
    begin
      b := q(i)(j);
      b := r(k).w(j);
      w := q(n1)(0 to hi);
      b := r(n2).v;
    end procedure;
  begin
    p(s, c);
  end process;
end architecture;
