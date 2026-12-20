library ieee;
use ieee.std_logic_1164.all;

entity line_buffer is
  generic (
    DEPTH : positive := 640;
    WIDTH : positive := 10
  );
  port (
    clk   : in  std_ulogic;
    sof   : in  std_ulogic;
    pixel : in  std_ulogic_vector(WIDTH - 1 downto 0);
    tap   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity line_buffer;

architecture rtl of line_buffer is
  type line_t is array (0 to DEPTH - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal mem : line_t;
begin
  shift : process (clk) is
    variable fill : natural range 0 to DEPTH := 0;
  begin
    if rising_edge(clk) then
      if sof = '1' then
        DEPTH := fill;
        fill := 0;
      elsif fill < DEPTH then
        fill := fill + 1;
      end if;
      mem <= pixel & mem(0 to DEPTH - 2);
      tap <= mem(DEPTH - 1);
    end if;
  end process shift;
end architecture rtl;
