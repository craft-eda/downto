-- The list of LRM 10.2 names no external name, and of a function call it
-- takes the actuals only. downto also adds the signal of an external name, and
-- what the rule gives for the prefix of an attribute that is a function and is
-- called (8.6, 9.3.4) or that is the type mark of a conversion: v in dimension
-- and conversion. The text covers the others: an element of an external name
-- is an indexed name whose prefix denotes a signal, and i in image is an
-- actual.
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK:   external: assignment
-- CHECK-NEXT:     sensitivity :e:u:v
-- CHECK-NOT: ,
-- CHECK:   element: assignment
-- CHECK-NEXT:     sensitivity :e:u:v, i
-- CHECK-NOT: ,
-- CHECK:   image: assignment
-- CHECK-NEXT:     sensitivity i
-- CHECK-NOT: ,
-- CHECK:   dimension: assignment
-- CHECK-NEXT:     sensitivity v
-- CHECK-NOT: ,
-- CHECK:   conversion: assignment
-- CHECK-NEXT:     sensitivity v, w
-- CHECK-NOT: ,
-- CHECK:   every: process
-- CHECK-NEXT:     sensitivity all: :e:u:v, i
-- CHECK-NOT: ,
-- FILE: t.vhd
entity s is end entity;
architecture a of s is
  signal v : bit_vector(0 to 3);
begin
end architecture;
entity e is end entity;
architecture a of e is
  signal i : integer range 0 to 3;
  signal x : bit_vector(0 to 3);
  signal y, z : bit;
  signal n, l : integer;
  signal v, w, c : bit_vector(0 to 3);
begin
  u : entity work.s;
  external : x <= << signal .e.u.v : bit_vector(0 to 3) >>;
  element : y <= << signal .e.u.v : bit_vector(0 to 3) >>(i);
  image : n <= integer'image(i)'length;
  dimension : l <= v'length(1);
  conversion : c <= v'subtype(w);
  every : process (all) is
  begin
    z <= << signal .e.u.v : bit_vector(0 to 3) >>(integer'succ(i) mod 4);
  end process;
end architecture;
