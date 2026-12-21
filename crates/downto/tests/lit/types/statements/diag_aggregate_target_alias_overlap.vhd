-- An object alias denotes the object it names (LRM 6.6.2), so an
-- aggregate target that names an object and, through an alias, the object
-- or a part containing what the other element names, identifies that
-- object twice (LRM 10.5.2.1, 10.6.2.1). The alias may be one of another
-- alias, and of a record element. NVC 1.23.1 and GHDL 6.1.0 accept every
-- one.
-- stmt_aggregate_target_alias_parts.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:364..366: error[DT0321]: v is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:401..405: error[DT0321]: v is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:438..440: error[DT0321]: v is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:476..478: error[DT0321]: w is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:512..515: error[DT0321]: r is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:554..557: error[DT0321]: r is identified by more than one element of the aggregate target
-- CHECK-NOT: error
-- FILE: t.vhd
entity al is
end entity;
architecture a of al is
  signal v : bit_vector(0 to 1);
  alias av is v;
  alias av2 is av;
  alias v1 is v(1);
  type rec is record
    a : bit_vector(0 to 1);
    b : bit;
  end record;
  signal r : rec;
  alias ra is r.a;
  alias rra is ra;
begin
  process is
    variable w : bit_vector(0 to 1);
    alias aw is w;
  begin
    (v(0), av) <= bit_vector'("011");
    (av2, v(1)) <= bit_vector'("011");
    (v, v1) <= bit_vector'("011");
    (w(0), aw) := bit_vector'("011");
    (ra, r.a) <= bit_vector'("0110");
    (r.a(0), rra) <= bit_vector'("011");
    wait;
  end process;
end architecture;
