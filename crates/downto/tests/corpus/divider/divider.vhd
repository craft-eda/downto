library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.div_pkg.all;

-- Iterative signed divider: one quotient bit per cycle, leading zeros skipped.
entity divider is
  generic (WIDTH : positive range 2 to 64 := 16);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    start     : in  std_ulogic;
    dividend  : in  signed(WIDTH - 1 downto 0);
    divisor   : in  signed(WIDTH - 1 downto 0);
    busy      : out std_ulogic;
    done      : out std_ulogic;
    by_zero   : out std_ulogic;
    quotient  : out signed(WIDTH - 1 downto 0);
    remainder : out signed(WIDTH - 1 downto 0)
  );
end entity divider;

architecture fsm of divider is
  type state_t is (idle, skip, shift, fixup, finished);

  signal state    : state_t;
  signal q        : unsigned(WIDTH - 1 downto 0);
  signal r        : unsigned(WIDTH downto 0);
  signal d        : unsigned(WIDTH - 1 downto 0);
  signal steps    : natural range 0 to WIDTH;
  signal neg_q, neg_r : std_ulogic;
begin
  control : process (clk) is
    variable trial : unsigned(WIDTH downto 0);
    variable rr    : unsigned(WIDTH downto 0);
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        state <= idle;
        by_zero <= '0';
      else
        case state is
          when idle =>
            if start = '1' then
              q <= unsigned(abs dividend);
              d <= unsigned(abs divisor);
              r <= (others => '0');
              neg_q <= dividend(WIDTH - 1) xor divisor(WIDTH - 1);
              neg_r <= dividend(WIDTH - 1);
              by_zero <= '1' when divisor = 0 else '0';
              state <= finished when divisor = 0 else skip;
            end if;
          when skip =>
            steps <= WIDTH - leading_zeros(q);
            q <= shift_left(q, leading_zeros(q));
            state <= shift when q /= 0 else fixup;
          when shift =>
            rr := r(WIDTH - 1 downto 0) & q(WIDTH - 1);
            trial := rr - ('0' & d);
            if trial(WIDTH) = '0' then
              r <= trial;
              q <= q(WIDTH - 2 downto 0) & '1';
            else
              r <= rr;
              q <= q(WIDTH - 2 downto 0) & '0';
            end if;
            steps <= steps - 1;
            if steps = 1 then
              state <= fixup;
            end if;
          when fixup =>
            if neg_q = '1' then
              q <= unsigned(-signed(q));
            end if;
            if neg_r = '1' then
              r <= '0' & unsigned(-signed(r(WIDTH - 1 downto 0)));
            end if;
            state <= finished;
          when finished =>
            done <= '1';
            state <= idle;
        end case;
      end if;
    end if;
  end process control;

  busy      <= '0' when state = idle else '1';
  quotient  <= signed(q);
  remainder <= signed(r(WIDTH - 1 downto 0));
end architecture fsm;
