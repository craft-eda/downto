-- The types of two instances of a package are distinct types, even with
-- equal generic maps, and so are the types of a package nested in them (DS-3,
-- LRM 4.9, 6.2). Each is named through its instance, also where only the
-- definition of another type of the instance names it, as an index or an
-- element, or as the type of a range whose bound only evaluation types (q_t).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type [[E1:[0-9]+]]: e_t = work.i1.e_t enumeration (a, b) range a to b
-- CHECK-NEXT:   type [[E2:[0-9]+]]: e_t = work.i2.e_t enumeration (a, b) range a to b
-- CHECK-NEXT:   type [[E3:[0-9]+]]: e_t = work.holder.i3.e_t enumeration (a, b) range a to b
-- CHECK:   type [[A1:[0-9]+]]: a_t = work.i1.a_t array (type [[E1]] range a to b) of type [[D4:[0-9]+]]
-- CHECK-NEXT:   type [[R1:[0-9]+]]: r_t = work.i1.r_t record (kind : type [[E1]]; data : type [[A1]])
-- CHECK-NEXT:   type [[A2:[0-9]+]]: a_t = work.i2.a_t array (type [[E2]] range a to b) of type [[D4]]
-- CHECK-NEXT:   type [[R2:[0-9]+]]: r_t = work.i2.r_t record (kind : type [[E2]]; data : type [[A2]])
-- CHECK:   type [[A3:[0-9]+]]: a_t = work.holder.i3.a_t array (type [[E3]] range a to b) of type
-- CHECK-NEXT:   type [[R3:[0-9]+]]: r_t = work.holder.i3.r_t record (kind : type [[E3]]; data : type [[A3]])
-- CHECK-NEXT:   type [[I2:[0-9]+]]: work.i2.e_t enumeration (a, b) range a to b
-- CHECK-NEXT:   type [[Q2:[0-9]+]]: q_t = work.i2.q_t array (type [[I2]] range a to b) of type
-- CHECK-NEXT:   type [[N1:[0-9]+]]: n_t = work.i1.inner.n_t range 0 to 9
-- CHECK-NEXT:   type [[N2:[0-9]+]]: n_t = work.i2.inner.n_t range 0 to 9
-- CHECK-NEXT:   port p1 : in type [[E1]], unresolved at
-- CHECK-NEXT:   port p2 : in type [[E2]], unresolved at
-- CHECK-NEXT:   port p3 : in type [[E3]], unresolved at
-- CHECK-NEXT:   port r1 : in type [[R1]], unresolved at
-- CHECK-NEXT:   port r2 : in type [[R2]], unresolved at
-- CHECK-NEXT:   port r3 : in type [[R3]], unresolved at
-- CHECK-NEXT:   port q2 : in type [[Q2]], unresolved at
-- CHECK-NEXT:   port n1 : in type [[N1]], unresolved at
-- CHECK-NEXT:   port n2 : in type [[N2]], unresolved at
-- FILE: t.vhd
package gp is
  generic (size : positive);
  type e_t is (a, b);
  type a_t is array (e_t) of bit_vector(size - 1 downto 0);
  type q_t is array (e_t'value("a") to b) of bit;
  type r_t is record
    kind : e_t;
    data : a_t;
  end record;
  package inner is
    type n_t is range 0 to 9;
  end package;
end package;
package i1 is new work.gp generic map (size => 4);
package i2 is new work.gp generic map (size => 4);
package holder is
  package i3 is new work.gp generic map (size => 8);
end package;
entity top is
  port (
    p1 : in work.i1.e_t;
    p2 : in work.i2.e_t;
    p3 : in work.holder.i3.e_t;
    r1 : in work.i1.r_t;
    r2 : in work.i2.r_t;
    r3 : in work.holder.i3.r_t;
    q2 : in work.i2.q_t;
    n1 : in work.i1.inner.n_t;
    n2 : in work.i2.inner.n_t);
end entity;
architecture rtl of top is
begin
end architecture;
