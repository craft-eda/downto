-- A type of a package instance that is made of a generic type has the actual
-- of the instance there, with its resolution (DS-3, DS-4, LRM 4.9, 6.3,
-- 6.5.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type [[L:[0-9]+]]: std_logic = ieee.std_logic_1164.std_ulogic enumeration
-- CHECK-NEXT:   type [[LP:[0-9]+]]: pair_t = work.logic_words.row_t array (type {{[0-9]+}} range 1 downto 0) of type [[L]]
-- CHECK-NEXT:   type [[B:[0-9]+]]: bit = std.standard.bit enumeration
-- CHECK-NEXT:   type [[BP:[0-9]+]]: pair_t = work.bit_words.row_t array (type {{[0-9]+}} range 1 downto 0) of type [[B]]
-- CHECK-NEXT:   type [[BR:[0-9]+]]: work.bit_words.row_t array (type {{[0-9]+}} range 3 to 4) of type [[B]]
-- CHECK-NEXT:   port l : in type [[LP]], elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT:   port b : in type [[BP]], unresolved at
-- CHECK-NEXT:   port o : in type [[BR]], unresolved at
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package words is
  generic (type data_t);
  type row_t is array (natural range <>) of data_t;
  subtype pair_t is row_t(1 downto 0);
end package;
library ieee;
use ieee.std_logic_1164.all;
package logic_words is new work.words generic map (data_t => std_logic);
package bit_words is new work.words generic map (data_t => bit);
entity top is
  port (
    l : in work.logic_words.pair_t;
    b : in work.bit_words.pair_t;
    o : in work.bit_words.row_t(3 to 4));
end entity;
architecture rtl of top is
begin
end architecture;
