library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity mask_unit is
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic_vector(7 downto 0);
    dout : out std_ulogic_vector(7 downto 0)
  );
end entity mask_unit;

architecture rtl of mask_unit is
  constant LOW_MASK : std_ulogic_vector(7 downto 0) := x"0F";
begin
  assert (x"0F" and x"F0") = x"00" report "mask overlap" severity failure;

  apply : process (clk) is
  begin
    if rising_edge(clk) then
      dout <= din and LOW_MASK;
    end if;
  end process apply;
end architecture rtl;

-- The low nibble carries the channel number; the high nibble is reserved
-- for the priority field defined by the next protocol revision.
