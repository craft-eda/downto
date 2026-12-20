library ieee;
use ieee.std_logic_1164.all;
use work.axi_types.all;
use work.apb_types.all;

entity axi_to_apb is
  port (
    clk     : in  std_ulogic;
    w_valid : in  std_ulogic;
    w_addr  : in  std_ulogic_vector(31 downto 0);
    w_strb  : in  strb_t;
    w_data  : in  std_ulogic_vector(31 downto 0);
    paddr   : out paddr_t;
    pwdata  : out std_ulogic_vector(31 downto 0);
    psel    : out std_ulogic
  );
end entity axi_to_apb;

architecture rtl of axi_to_apb is
  signal held : word_t := (others => '0');
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      psel <= '0';
      if w_valid = '1' and w_strb = "1111" then
        held  <= w_data;
        paddr <= w_addr(11 downto 0);
        psel  <= '1';
      end if;
    end if;
  end process;
  pwdata <= held;
end architecture rtl;
