-- The class of an external name is not known here, and neither is that of
-- an attribute whose prefix is a slice of one, however long the chain and
-- static the ranges (LRM 8.7, 9.4.2).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK:   138..190 <<signal ^.a.s : bit_vector(0 to 3)>>(0 to 1)'length : unknown
-- CHECK:   220..280 <<signal ^.a.s : bit_vector(0 to 3)>>(0 to 2)(0 to 1)'length : unknown
-- CHECK:   311..355 <<signal ^.a.s : bit_vector(0 to 3)>>'length : unknown
-- CHECK:   384..436 <<signal ^.a.s : bit_vector(0 to g)>>(0 to 1)'length : unknown
-- FILE: t.vhd
entity e is
  generic (g : integer := 3);
end entity;
architecture a of e is
  signal s : bit_vector(0 to 3);
  constant one : integer := <<signal ^.a.s : bit_vector(0 to 3)>>(0 to 1)'length;
  constant two : integer := <<signal ^.a.s : bit_vector(0 to 3)>>(0 to 2)(0 to 1)'length;
  constant all4 : integer := <<signal ^.a.s : bit_vector(0 to 3)>>'length;
  constant el : integer := <<signal ^.a.s : bit_vector(0 to g)>>(0 to 1)'length;
begin
end architecture;
