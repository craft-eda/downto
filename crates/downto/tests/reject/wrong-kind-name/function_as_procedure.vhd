library ieee;
use ieee.std_logic_1164.all;

entity frame_parity is
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    data  : in  std_ulogic_vector(7 downto 0);
    flag  : out std_ulogic
  );
end entity frame_parity;

architecture rtl of frame_parity is
  function parity(v : std_ulogic_vector) return std_ulogic is
  begin
    return xor v;
  end function;
  signal running : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) and valid = '1' then
      parity(data);
      running <= running xor parity(data);
    end if;
  end process;
  flag <= running;
end architecture rtl;
