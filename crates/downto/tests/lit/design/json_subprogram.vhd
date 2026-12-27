-- The JSON of a callee: its declaration, the block that declares it, its
-- parameters with class, mode and the value that shapes it, its own objects and
-- its statements (DS-1, DS-10). A return statement of a procedure has no value
-- (LRM 10.13), and a bound that a parameter gives is an expression (DS-3).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "indexes":[{"type":0,"range":{"dynamic":{"bounds":{"left":18,"direction":"downto","right":19}}}}],"element"
-- CHECK-SAME: "subprograms":[{"declaration":4,"within":{"region":0},"kind":"procedure","parameters":[{"object":4,"class":"signal","mode":"out","value":null},{"object":5,"class":"constant","mode":"in","value":null},{"object":6,"class":"constant","mode":"in","value":3}],"locals":[7],"body":{"statements":[3,4]},"span":[1,146,147]},{"declaration":4,"within":{"region":0},"kind":"procedure","parameters":[{"object":8,"class":"signal","mode":"out","value":null},{"object":9,"class":"constant","mode":"in","value":null},{"object":10,"class":"constant","mode":"in","value":null}],"locals":[11],"body":{"statements":[6,7]},"span":[1,146,147]}]
-- CHECK-SAME: "kind":{"return":{"value":null}}
-- FILE: t.vhd
entity top is
  port (v : in bit_vector(1 downto 0); i : in natural);
end entity;
architecture rtl of top is
  signal n, m : natural;
  procedure p(signal o : out natural; x : bit_vector; width : natural) is
    variable y : bit_vector(width downto x'right);
  begin
    if x(0) = '1' then
      return;
    end if;
    o <= y'length;
  end procedure;
begin
  p(n, v, 3);
  p(m, v, i);
end architecture;
