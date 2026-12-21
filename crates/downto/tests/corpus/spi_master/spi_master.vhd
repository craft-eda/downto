library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity spi_master is
  generic (
    WIDTH   : positive := 8;
    CPOL    : bit      := '0';
    CPHA    : bit      := '0';
    CLK_DIV : positive := 4;
    LSB_FIRST : boolean := false
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    start   : in  std_ulogic;
    tx_data : in  std_ulogic_vector(WIDTH - 1 downto 0);
    rx_data : out std_ulogic_vector(WIDTH - 1 downto 0);
    busy    : out std_ulogic;
    sclk    : out std_ulogic;
    mosi    : out std_ulogic;
    miso    : in  std_ulogic;
    cs_n    : out std_ulogic
  );
begin
  assert CLK_DIV mod 2 = 0 or CLK_DIV = 1
    report "CLK_DIV must be even" severity failure;
end entity spi_master;

-- Counter-based implementation: one shared divider drives both edges. After
-- the last edge chip select stays active for another half period.
architecture counter of spi_master is
  constant IDLE_LEVEL : std_ulogic := to_x01(CPOL);
  signal divider  : natural range 0 to CLK_DIV - 1;
  signal edges    : natural range 0 to 2 * WIDTH + 1;
  signal shift_tx : std_ulogic_vector(WIDTH - 1 downto 0);
  signal shift_rx : std_ulogic_vector(WIDTH - 1 downto 0);
  signal sclk_i   : std_ulogic;

  function order(v : std_ulogic_vector) return std_ulogic_vector is
    variable r : std_ulogic_vector(v'range);
  begin
    if not LSB_FIRST then
      return v;
    end if;
    for i in v'range loop
      r(v'high - i + v'low) := v(i);
    end loop;
    return r;
  end function;
begin
  process (clk) is
    variable sample_edge : boolean;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        edges   <= 0;
        sclk_i  <= IDLE_LEVEL;
        divider <= 0;
      elsif edges = 0 then
        sclk_i <= IDLE_LEVEL;
        if start = '1' then
          shift_tx <= order(tx_data);
          edges    <= 2 * WIDTH + 1;
          divider  <= CLK_DIV / 2 - 1;
        end if;
      elsif divider /= 0 then
        divider <= divider - 1;
      else
        divider <= CLK_DIV / 2 - 1;
        edges   <= edges - 1;
        if edges > 1 then
          sclk_i <= not sclk_i;
          -- Edge edges - 1 counts down from 2 * WIDTH: even ones lead with
          -- CPHA = 0, odd ones with CPHA = 1.
          sample_edge := ((edges - 1) mod 2 = 0) = (CPHA = '0');
          if sample_edge then
            shift_rx <= shift_rx(WIDTH - 2 downto 0) & miso;
          elsif edges - 1 /= 2 * WIDTH then
            -- The first bit is already on mosi before the first edge.
            shift_tx <= shift_tx(WIDTH - 2 downto 0) & '0';
          end if;
        end if;
      end if;
    end if;
  end process;

  sclk    <= sclk_i;
  mosi    <= shift_tx(WIDTH - 1);
  cs_n    <= '1' when edges = 0 else '0';
  busy    <= '1' when edges /= 0 else '0';
  rx_data <= order(shift_rx);
end architecture counter;

-- State-machine implementation with explicit setup and hold phases.
architecture fsm of spi_master is
  type phase_t is (IDLE, SETUP, LEAD, TRAIL, HOLD);
  signal phase   : phase_t;
  signal timer   : natural range 0 to CLK_DIV;
  signal bit_num : natural range 0 to WIDTH - 1;
  signal tx_reg, rx_reg : std_ulogic_vector(WIDTH - 1 downto 0);
  function first_bit return natural is
  begin
    if LSB_FIRST then
      return 0;
    end if;
    return WIDTH - 1;
  end function;
  constant FIRST : natural := first_bit;
  constant HALF  : natural := maximum(1, CLK_DIV / 2);
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        phase <= IDLE;
      elsif timer /= 0 then
        timer <= timer - 1;
      else
        timer <= HALF - 1;
        case phase is
          when IDLE =>
            if start = '1' then
              tx_reg  <= tx_data;
              bit_num <= FIRST;
              phase   <= SETUP;
            end if;
          when SETUP =>
            phase <= LEAD;
          when LEAD =>
            if CPHA = '0' then
              rx_reg(bit_num) <= miso;
            end if;
            phase <= TRAIL;
          when TRAIL =>
            if CPHA = '1' then
              rx_reg(bit_num) <= miso;
            end if;
            if bit_num = WIDTH - 1 - FIRST then
              phase <= HOLD;
            else
              bit_num <= bit_num - 1 when not LSB_FIRST else bit_num + 1;
              phase   <= LEAD;
            end if;
          when HOLD =>
            phase <= IDLE;
        end case;
      end if;
    end if;
  end process;

  with phase select sclk <=
    not to_x01(CPOL) when LEAD,
    to_x01(CPOL) when others;
  mosi    <= tx_reg(bit_num);
  cs_n    <= '1' when phase = IDLE else '0';
  busy    <= '0' when phase = IDLE else '1';
  rx_data <= rx_reg;
end architecture fsm;
