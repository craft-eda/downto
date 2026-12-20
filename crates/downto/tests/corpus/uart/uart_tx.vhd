library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.uart_pkg.all;

entity uart_tx is
  generic (
    CLOCK_HZ  : positive   := 50_000_000;
    BAUD      : positive   := 115_200;
    DATA_BITS : positive range 5 to 9 := 8;
    PARITY    : parity_t   := NONE;
    STOP      : stop_bits_t := ONE
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    data  : in  std_ulogic_vector(DATA_BITS - 1 downto 0);
    valid : in  std_ulogic;
    ready : out std_ulogic;
    txd   : out std_ulogic
  );
end entity uart_tx;

architecture rtl of uart_tx is
  constant DIV   : positive := divisor(CLOCK_HZ, BAUD);
  constant BITS  : positive := frame_bits(DATA_BITS, PARITY, STOP);
  signal tick_count : unsigned(counter_width(DIV) - 1 downto 0);
  signal shifter    : std_ulogic_vector(BITS - 1 downto 0);
  signal remaining  : natural range 0 to BITS;
begin
  ready <= '1' when remaining = 0 else '0';
  txd   <= shifter(0) when remaining /= 0 else '1';

  transmit : process (clk) is
    variable frame : std_ulogic_vector(BITS - 1 downto 0);
  begin
    if rising_edge(clk) then
      if rst = '1' then
        remaining  <= 0;
        tick_count <= (others => '0');
        shifter    <= (others => '1');
      elsif remaining = 0 then
        if valid = '1' then
          frame := (others => '1');
          frame(0) := '0';
          frame(DATA_BITS downto 1) := data;
          if PARITY /= NONE then
            frame(DATA_BITS + 1) := parity_bit(data, PARITY);
          end if;
          shifter    <= frame;
          remaining  <= BITS;
          tick_count <= to_unsigned(DIV - 1, tick_count'length);
        end if;
      elsif tick_count = 0 then
        shifter    <= '1' & shifter(shifter'high downto 1);
        remaining  <= remaining - 1;
        tick_count <= to_unsigned(DIV - 1, tick_count'length);
      else
        tick_count <= tick_count - 1;
      end if;
    end if;
  end process transmit;
end architecture rtl;
