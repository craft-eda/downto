-- The list of LRM 10.2 names no external name and applies its rule to the
-- prefix of an attribute that denotes no signal, not to the expression after
-- it. downto adds the signal of an external name, and what the rule gives for
-- the expression: a process that reads them resumes when they change. An
-- element of an external name is an indexed name whose prefix denotes a
-- signal, which the text covers.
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
  signal n : integer;
begin
  u : entity work.s;
  external : x <= << signal .e.u.v : bit_vector(0 to 3) >>;
  element : y <= << signal .e.u.v : bit_vector(0 to 3) >>(i);
  image : n <= integer'image(i)'length;
  every : process (all) is
  begin
    z <= << signal .e.u.v : bit_vector(0 to 3) >>(integer'succ(i) mod 4);
  end process;
end architecture;
