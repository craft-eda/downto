library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.uart_pkg.all;

entity uart_rx is
  generic (
    CLOCK_HZ  : positive    := 50_000_000;
    BAUD      : positive    := 115_200;
    DATA_BITS : positive range 5 to 9 := 8;
    PARITY    : parity_t    := NONE
  );
  port (
    clk        : in  std_ulogic;
    rst        : in  std_ulogic;
    rxd        : in  std_ulogic;
    data       : out std_ulogic_vector(DATA_BITS - 1 downto 0);
    valid      : out std_ulogic;
    parity_err : out std_ulogic;
    frame_err  : out std_ulogic
  );
end entity uart_rx;

architecture rtl of uart_rx is
  constant DIV : positive := divisor(CLOCK_HZ, BAUD);
  type state_t is (IDLE, START, DATA_BIT, PARITY_BIT, STOP_BIT);
  signal state   : state_t;
  signal sync    : std_ulogic_vector(2 downto 0);
  signal ticks   : natural range 0 to DIV - 1;
  signal index   : natural range 0 to DATA_BITS - 1;
  signal shifter : std_ulogic_vector(DATA_BITS - 1 downto 0);
  alias line_in : std_ulogic is sync(sync'high);
begin
  receive : process (clk) is
  begin
    if rising_edge(clk) then
      sync  <= sync(sync'high - 1 downto 0) & rxd;
      valid <= '0';
      if rst = '1' then
        state      <= IDLE;
        sync       <= (others => '1');
        parity_err <= '0';
        frame_err  <= '0';
      elsif state = IDLE then
        if line_in = '0' then
          state <= START;
          ticks <= DIV / 2;
        end if;
      elsif ticks /= 0 then
        ticks <= ticks - 1;
      else
        ticks <= DIV - 1;
        case state is
          when START =>
            state <= DATA_BIT when line_in = '0' else IDLE;
            index <= 0;
          when DATA_BIT =>
            shifter <= line_in & shifter(shifter'high downto 1);
            if index = DATA_BITS - 1 then
              state <= PARITY_BIT when PARITY /= NONE else STOP_BIT;
            else
              index <= index + 1;
            end if;
          when PARITY_BIT =>
            parity_err <= line_in xor parity_bit(shifter, PARITY);
            state      <= STOP_BIT;
          when STOP_BIT =>
            frame_err <= not line_in;
            data      <= shifter;
            valid     <= '1';
            state     <= IDLE;
          when IDLE =>
            null;
        end case;
      end if;
    end if;
  end process receive;
end architecture rtl;
