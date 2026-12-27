-- The JSON of the attributes: the declaration of each, what it belongs to, its
-- subtype and value, and the place of the specification, the same for all it
-- decorates (DS-1, DS-5). The table is there though its part is pending (DS-12).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "attributes":[{"declaration":1,"of":"entity","type":1,"value":1,"span":[1,72,73]},{"declaration":1,"of":{"object":0},"type":1,"value":2,"span":[1,108,109]},{"declaration":1,"of":"architecture","type":1,"value":3,"span":[1,201,202]},{"declaration":1,"of":{"declaration":3},"type":1,"value":4,"span":[1,243,244]},{"declaration":1,"of":{"process":0},"type":1,"value":5,"span":[1,275,276]},{"declaration":1,"of":{"region":1},"type":1,"value":5,"span":[1,275,276]}],"pending":["attributes"]

-- FILE: t.vhd
entity top is
  port (p : in bit);
  attribute n : integer;
  attribute n of top : entity is 1;
  attribute n of p : signal is 2;
end entity;
architecture rtl of top is
  type t is (a, b);
  attribute n of rtl : architecture is 3;
  attribute n of t : type is 4;
  attribute n of q, g : label is 5;
begin
  q : process
  begin
    wait;
  end process;
  g : block is
  begin
  end block;
end architecture;
