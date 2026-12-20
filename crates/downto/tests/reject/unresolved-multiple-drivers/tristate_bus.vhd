library ieee;
use ieee.std_logic_1164.all;

entity reg_bank is
  port (
    clk      : in  std_ulogic;
    sel_ctrl : in  std_ulogic;
    sel_stat : in  std_ulogic;
    wr       : in  std_ulogic;
    wdata    : in  std_ulogic_vector(7 downto 0);
    rdata    : out std_ulogic_vector(7 downto 0)
  );
end entity reg_bank;

architecture rtl of reg_bank is
  signal ctrl_reg : std_ulogic_vector(7 downto 0) := (others => '0');
  signal stat_reg : std_ulogic_vector(7 downto 0) := x"a5";
  signal bus_q    : std_ulogic_vector(7 downto 0);
begin
  write : process (clk) is
  begin
    if rising_edge(clk) then
      if wr = '1' and sel_ctrl = '1' then
        ctrl_reg <= wdata;
      end if;
    end if;
  end process write;

  bus_q <= ctrl_reg when sel_ctrl = '1' else (others => 'Z');
  bus_q <= stat_reg when sel_stat = '1' else (others => 'Z');

  rdata <= bus_q;
end architecture rtl;
