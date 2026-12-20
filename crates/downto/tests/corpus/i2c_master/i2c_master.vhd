-- Byte-level I2C master with open-drain outputs and a quarter-bit tick.
library i2c_lib;
context i2c_lib.i2c_context;

entity i2c_master is
  generic (
    -- System clocks per quarter of an SCL period.
    QUARTER : positive := 4
  );
  port (
    clk       : in    std_ulogic;
    rst       : in    std_ulogic;
    cmd_valid : in    std_ulogic;
    cmd       : in    i2c_cmd_t;
    cmd_data  : in    byte_t;
    cmd_ack   : in    std_ulogic;
    busy      : out   std_ulogic;
    done      : out   std_ulogic;
    rx_data   : out   byte_t;
    rx_ack    : out   std_ulogic;
    scl       : inout std_logic;
    sda       : inout std_logic
  );
end entity i2c_master;

architecture rtl of i2c_master is
  constant DIV_BITS : positive := divider_width(QUARTER);

  type state_t is (IDLE, START, BITS, STOP, FINISH);
  signal state   : state_t := IDLE;
  signal phase   : phase_t := P0;
  signal tick    : std_ulogic := '0';
  signal divider : unsigned(DIV_BITS - 1 downto 0) := (others => '0');
  signal scl_r   : std_ulogic := '1';
  signal sda_r   : std_ulogic := '1';
  signal active  : i2c_cmd_t := CMD_IDLE;
  signal shift   : std_ulogic_vector(8 downto 0) := (others => '1');
  signal count   : natural range 0 to 8 := 0;
begin
  -- Open-drain drivers: a '1' releases the line to the pull-up.
  scl <= '0' when scl_r = '0' else 'Z';
  sda <= '0' when sda_r = '0' else 'Z';

  busy <= '0' when state = IDLE else '1';

  ticker : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if rst = '1' or state = IDLE then
        divider <= (others => '0');
      elsif divider = QUARTER - 1 then
        divider <= (others => '0');
        tick    <= '1';
      else
        divider <= divider + 1;
      end if;
    end if;
  end process ticker;

  control : process (clk) is
    variable sampled : std_ulogic;
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        state  <= IDLE;
        phase  <= P0;
        scl_r  <= '1';
        sda_r  <= '1';
        active <= CMD_IDLE;
      else
        case state is
          when IDLE =>
            phase <= P0;
            if cmd_valid = '1' then
              active <= cmd;
              count  <= 8;
              case cmd is
                when CMD_START => state <= START;
                when CMD_STOP  => state <= STOP;
                when CMD_WRITE =>
                  shift <= cmd_data & '1';
                  state <= BITS;
                when CMD_READ =>
                  shift <= x"FF" & cmd_ack;
                  state <= BITS;
                when CMD_IDLE => null;
              end case;
            end if;

          when START =>
            if tick = '1' then
              case phase is
                when P0 => sda_r <= '1';
                when P1 => scl_r <= '1';
                when P2 => sda_r <= '0';
                when P3 =>
                  scl_r <= '0';
                  state <= FINISH;
              end case;
              phase <= P0 when phase = phase_t'high else phase_t'succ(phase);
            end if;

          when BITS =>
            if tick = '1' then
              case phase is
                when P0 => sda_r <= shift(8);
                when P1 => scl_r <= '1';
                when P2 =>
                  -- Clock stretching: hold the phase while a target keeps SCL low.
                  if to_x01(scl) /= '0' then
                    sampled := to_x01(sda);
                    shift   <= shift(7 downto 0) & sampled;
                  end if;
                when P3 =>
                  scl_r <= '0';
                  if count = 0 then
                    state <= FINISH;
                  else
                    count <= count - 1;
                  end if;
              end case;
              if not (phase = P2 and to_x01(scl) = '0') then
                phase <= P0 when phase = phase_t'high else phase_t'succ(phase);
              end if;
            end if;

          when STOP =>
            if tick = '1' then
              case phase is
                when P0 => sda_r <= '0';
                when P1 => scl_r <= '1';
                when P2 => sda_r <= '1';
                when P3 => state <= FINISH;
              end case;
              phase <= P0 when phase = phase_t'high else phase_t'succ(phase);
            end if;

          when FINISH =>
            done  <= '1';
            state <= IDLE;
            if is_transfer(active) then
              -- shift holds the eight data bits followed by the acknowledge bit.
              rx_data <= shift(8 downto 1);
              rx_ack  <= shift(0);
            end if;
        end case;
      end if;
    end if;
  end process control;
end architecture rtl;
