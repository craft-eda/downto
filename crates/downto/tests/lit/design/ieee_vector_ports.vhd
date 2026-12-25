-- Ports of the IEEE types have the declaration of their base type, the
-- index range that follows from the generics and the function that resolves
-- their elements (DS-3, DS-4, LRM 4.6, 5.3.2, 6.3, 16.7, 16.8.5).
-- RUN: downto design --top work.top -g width=16 t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type [[LOGIC:[0-9]+]]: std_logic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK:   type [[VEC:[0-9]+]]: ieee.std_logic_1164.std_ulogic_vector array (type {{[0-9]+}} range 15 downto 0) of type
-- CHECK:   type [[UNS:[0-9]+]]: ieee.numeric_std.unresolved_unsigned array (type {{[0-9]+}} range 15 downto 0) of type
-- CHECK:   type [[SGN:[0-9]+]]: ieee.numeric_std.unresolved_signed array (type {{[0-9]+}} range 0 to 15) of type
-- CHECK:   generic width : type {{[0-9]+}} = 16 at
-- CHECK-NEXT:   generic reset : type {{[0-9]+}} = "10XZ" (0 to 3) at
-- CHECK-NEXT:   port clk : in type [[LOGIC]], resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT:   port raw : in type {{[0-9]+}}, unresolved at
-- CHECK-NEXT:   port data : in type [[VEC]], elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT:   port count : out type [[UNS]], elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT:   port offset : out type [[SGN]], elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity top is
  generic (
    width : positive := 8;
    reset : std_logic_vector := "10XZ");
  port (
    clk    : in std_logic;
    raw    : in std_ulogic;
    data   : in std_logic_vector(width - 1 downto 0);
    count  : out unsigned(width - 1 downto 0);
    offset : out signed(0 to width - 1));
end entity;
architecture rtl of top is
begin
end architecture;
