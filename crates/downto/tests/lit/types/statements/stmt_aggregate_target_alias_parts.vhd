-- An alias of a part of an object stands for that part in an aggregate
-- target: beside another part of the object it is not reported, as the
-- indices are not evaluated, and beside an element of another record
-- element it is disjoint (LRM 6.6.2, 10.5.2.1). NVC 1.23.1 and GHDL 6.1.0
-- accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.al entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity al is
end entity;
architecture a of al is
  type rec is record
    a : bit_vector(0 to 1);
    b : bit;
  end record;
  signal v : bit_vector(0 to 1);
  alias v1 is v(1);
  signal r : rec;
  alias ra is r.a;
  alias rra is ra;
  alias ra0 is ra(0);
begin
  process is
  begin
    (v(0), v1) <= bit_vector'("01");
    (r.b, ra) <= bit_vector'("011");
    (rra, r.b) <= bit_vector'("011");
    (ra0, r.a(1)) <= bit_vector'("01");
    wait;
  end process;
end architecture;
