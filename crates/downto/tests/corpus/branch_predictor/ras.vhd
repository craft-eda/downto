-- Circular return address stack. Overflow overwrites the oldest entry;
-- popping an empty stack returns zero and is counted.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library bp_lib;
use bp_lib.bp_pkg.all;

entity ras is
  generic (
    DEPTH : positive := 4
  );
  port (
    clk        : in  std_ulogic;
    push       : in  std_ulogic;
    pop        : in  std_ulogic;
    push_addr  : in  pc_t;
    top        : out pc_t;
    underflows : out natural
  );
end entity ras;

architecture rtl of ras is
  signal stack : pc_array(0 to DEPTH - 1) := (others => (others => '0'));
  signal ptr   : natural range 0 to DEPTH - 1 := 0;
  signal fill  : natural range 0 to DEPTH := 0;
  signal under : natural := 0;
begin
  top <= stack((ptr + DEPTH - 1) mod DEPTH) when fill > 0 else (others => '0');
  underflows <= under;

  update : process (clk) is
  begin
    if rising_edge(clk) then
      if push = '1' then
        stack(ptr) <= push_addr;
        ptr  <= (ptr + 1) mod DEPTH;
        fill <= fill + 1 when fill < DEPTH else DEPTH;
      elsif pop = '1' then
        if fill = 0 then
          under <= under + 1;
        else
          ptr  <= (ptr + DEPTH - 1) mod DEPTH;
          fill <= fill - 1;
        end if;
      end if;
    end if;
  end process update;
end architecture rtl;
