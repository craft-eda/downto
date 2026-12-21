library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.scoreboard_pkg.all;

entity mac_pipe_tb is
  generic (
    STAGES  : positive := 3;
    SAMPLES : positive := 200
  );
end entity mac_pipe_tb;

architecture sim of mac_pipe_tb is
  constant IN_WIDTH  : positive := 8;
  constant OUT_WIDTH : positive := sample_t'length;
  shared variable board : scoreboard_t;

  signal clk     : std_ulogic := '0';
  signal valid_i, valid_o : std_ulogic := '0';
  signal a, b    : signed(IN_WIDTH - 1 downto 0) := (others => '0');
  signal c, y    : signed(OUT_WIDTH - 1 downto 0) := (others => '0');
  signal running : boolean := true;

  -- Park-Miller minimal standard generator using Schrage's factorisation.
  procedure advance(seed : inout positive; value : out integer; low, high : integer) is
    variable t : integer;
  begin
    t := 16807 * (seed mod 127773) - 2836 * (seed / 127773);
    seed := t when t > 0 else t + 2147483647;
    value := low + seed mod (high - low + 1);
  end procedure;

  function model(a, b : integer; c : integer) return sample_t is
    constant LIMIT : integer := 2 ** (OUT_WIDTH - 1);
    variable r : integer := a * b + c;
  begin
    r := LIMIT - 1 when r >= LIMIT else -LIMIT when r < -LIMIT else r;
    return std_ulogic_vector(to_signed(r, OUT_WIDTH));
  end function;
begin
  clk <= not clk after 4 ns when running;

  dut : entity work.mac_pipe
    generic map (IN_WIDTH => IN_WIDTH, OUT_WIDTH => OUT_WIDTH, STAGES => STAGES)
    port map (clk => clk, valid_i => valid_i, a => a, b => b, c => c, valid_o => valid_o, y => y);

  driver : process is
    variable seed : positive := 42;
    variable va, vb, vc : integer;
  begin
    for i in 1 to SAMPLES loop
      advance(seed, va, -128, 127);
      advance(seed, vb, -128, 127);
      advance(seed, vc, -2 ** 15, 2 ** 15 - 1);
      wait until falling_edge(clk);
      a <= to_signed(va, IN_WIDTH);
      b <= to_signed(vb, IN_WIDTH);
      c <= to_signed(vc, OUT_WIDTH);
      valid_i <= '1';
      board.expect(model(va, vb, vc), "#" & integer'image(i));
    end loop;
    wait until falling_edge(clk);
    valid_i <= '0';
    wait;
  end process driver;

  monitor : process (clk) is
  begin
    if rising_edge(clk) and valid_o = '1' then
      board.check(std_ulogic_vector(y));
    end if;
  end process monitor;

  finish : process is
  begin
    wait for (SAMPLES + STAGES + 4) * 8 ns;
    report "matches=" & integer'image(board.matches) & " errors=" & integer'image(board.errors)
      & " pending=" & integer'image(board.pending);
    assert board.errors = 0 and board.pending = 0 severity failure;
    board.flush;
    running <= false;
    report "scoreboard_tb: PASS";
    wait for 8 ns;
    std.env.finish;
  end process finish;
end architecture sim;
