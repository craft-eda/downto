package slot_types is
  generic (type entry_t; DEPTH : positive);
  type slot_array is array (0 to DEPTH - 1) of entry_t;
  subtype slot_index is natural range 0 to DEPTH - 1;
end package slot_types;

library ieee;
use ieee.std_logic_1164.all;

entity cmd_buffer is
  port (
    clk  : in  std_ulogic;
    we   : in  std_ulogic;
    slot : in  natural range 0 to 7;
    cmd  : in  std_ulogic_vector(15 downto 0);
    q    : out std_ulogic_vector(15 downto 0)
  );
end entity cmd_buffer;

architecture rtl of cmd_buffer is
  package cmd_slots is new work.slot_types
    generic map (entry_t => std_ulogic_vector(15 downto 0), DEPTH => 8);
  signal store : cmd_slots.slot_array := (others => (others => '0'));
  signal last  : cmd_slots.slot_t := (others => '0');
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' then
        store(slot) <= cmd;
        last <= cmd;
      end if;
    end if;
  end process;
  q <= store(slot);
end architecture rtl;
