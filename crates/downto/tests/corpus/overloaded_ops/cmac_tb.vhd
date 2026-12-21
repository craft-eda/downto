library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library math;
use math.cplx_pkg.all;

entity cmac_tb is
  generic (
    WIDTH     : positive := 10;
    CONJUGATE : boolean := false
  );
end entity cmac_tb;

architecture sim of cmac_tb is
  constant GUARD : natural := 3;
  subtype in_t is cplx(re(WIDTH - 1 downto 0), im(WIDTH - 1 downto 0));
  subtype out_t is cplx(re(2 * WIDTH + GUARD - 1 downto 0), im(2 * WIDTH + GUARD - 1 downto 0));
  type vector_t is array (natural range <>) of in_t;

  constant XS : vector_t := (to_cplx(3, 4, WIDTH), to_cplx(-2, 7, WIDTH), to_cplx(width => WIDTH, re => 5, im => -5));
  constant YS : vector_t := (to_cplx(1, -1, WIDTH), to_cplx(0, 2, WIDTH), resize(unit(WIDTH), WIDTH));

  function reference(conj_b : boolean) return cplx is
    variable total : cplx(re(31 downto 0), im(31 downto 0)) := to_cplx(0, 0, 32);
  begin
    for i in XS'range loop
      if conj_b then
        total := resize(total + XS(i) * conj(YS(i)), 32);
      else
        total := resize(total + XS(i) * YS(i), 32);
      end if;
    end loop;
    return total;
  end function;

  constant EXPECTED : cplx := reference(CONJUGATE);
  constant ONE      : signed := unit(4);

  signal clk   : std_ulogic := '0';
  signal clear : std_ulogic := '1';
  signal en    : std_ulogic := '0';
  signal a, b  : in_t := to_cplx(0, 0, WIDTH);
  signal acc   : out_t;
  signal mag   : unsigned(2 * WIDTH + GUARD downto 0);
  signal stop  : boolean := false;
begin
  assert ONE = "0001" severity failure;
  assert cplx'(unit(8)) = to_cplx(1, 0) severity failure;
  assert to_cplx(3, 4) * 2 = 2 * to_cplx(3, 4) severity failure;
  assert -to_cplx(1, 1) - to_cplx(1, 1) = to_cplx(-2, -2) severity failure;
  assert scale(to_cplx(7, -7), round => false) = to_cplx(3, -4) severity failure;
  assert scale(to_cplx(7, -7)) = to_cplx(4, -3) severity failure;
  assert abs to_cplx(-3, 4) = 7 severity failure;

  clk <= not clk after 5 ns when not stop;

  dut : entity work.cmac
    generic map (WIDTH => WIDTH, GUARD => GUARD, CONJUGATE => CONJUGATE)
    port map (clk => clk, clear => clear, en => en, a => a, b => b, acc => acc, mag => mag);

  drive : process is
  begin
    wait until rising_edge(clk);
    clear <= '0';
    for i in XS'range loop
      a <= XS(i);
      b <= YS(i);
      en <= '1';
      wait until rising_edge(clk);
    end loop;
    en <= '0';
    wait until rising_edge(clk);
    assert acc = EXPECTED
      report "accumulated " & to_string(acc) & ", expected " & to_string(EXPECTED)
      severity error;
    report "overloaded_ops: PASS";
    stop <= true;
    wait for 10 ns;
    std.env.finish;
  end process drive;
end architecture sim;
