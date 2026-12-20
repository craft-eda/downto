library ieee;
use ieee.std_logic_1164.all;

entity shadow_regs is
  generic (
    DEPTH : positive := 12;
    WIDTH : positive := 8
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    we    : in  std_ulogic;
    addr  : in  natural range 0 to DEPTH - 1;
    wdata : in  std_ulogic_vector(WIDTH - 1 downto 0);
    dirty : out std_ulogic_vector(DEPTH - 1 downto 0)
  );
end entity shadow_regs;

architecture rtl of shadow_regs is
  constant CLEAN : std_ulogic_vector(DEPTH - 1 downto 0) := x"000";
  constant MARKS : std_ulogic_vector(DEPTH - 1 downto 0) := x"0F0F";
  signal flags   : std_ulogic_vector(DEPTH - 1 downto 0) := CLEAN;
begin
  track : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        flags <= CLEAN;
      elsif we = '1' then
        flags(addr) <= '1';
      end if;
    end if;
  end process track;
  dirty <= flags or MARKS when rst = '1' else flags;
end architecture rtl;
