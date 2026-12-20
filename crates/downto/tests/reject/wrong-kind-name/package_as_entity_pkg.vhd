package uart_defs is
  constant BAUD_DIV : positive := 868;
end package uart_defs;

entity uart_baud is
  generic (DIV : positive := 868);
  port (clk : in bit; tick : out bit);
end entity uart_baud;

architecture rtl of uart_baud is
  signal n : natural range 0 to DIV - 1 := 0;
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      n <= (n + 1) mod DIV;
    end if;
  end process;
  tick <= '1' when n = 0 else '0';
end architecture rtl;
