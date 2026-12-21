library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

entity arbiter_tb is
  generic (N : positive := 6);
end entity arbiter_tb;

architecture sim of arbiter_tb is
  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal done    : std_ulogic := '0';
  signal req     : std_ulogic_vector(N - 1 downto 0) := (others => '0');
  signal running : boolean := true;

  type grants_t is array (boolean) of std_ulogic_vector(N - 1 downto 0);
  signal grants : grants_t;
  -- Grants a behavioural model expects, per policy.
  signal expected : grants_t;
  signal ref_grant : std_ulogic_vector(3 downto 0);
  signal ref_any   : std_ulogic;
begin
  clk <= not clk after 5 ns when running;
  rst <= '0' after 12 ns;

  policies : for policy in boolean generate
    dut : entity work.arbiter
      generic map (N => N, ROUND_ROBIN => policy)
      port map (clk => clk, rst => rst, req => req, done => done,
                grant => grants(policy), owner => open);
  end generate policies;

  reference : entity work.prio4
    port map (req => req(3 downto 0), grant => ref_grant, index => open, any => ref_any);

  -- The model holds a grant until the owner is done or nothing is granted.
  -- Fixed priority isolates the lowest request with two's complement
  -- arithmetic; round robin searches the requesters cyclically, starting
  -- after the last one granted.
  model : process (clk) is
    variable last : natural range 0 to N - 1 := N - 1;
    variable r    : unsigned(N - 1 downto 0);
    variable next_grant : std_ulogic_vector(N - 1 downto 0);
  begin
    if rising_edge(clk) then
      if rst = '1' then
        expected <= (others => (others => '0'));
        last := N - 1;
      else
        if expected(false) = (N - 1 downto 0 => '0') or done = '1' then
          r := unsigned(req);
          expected(false) <= std_ulogic_vector(r and (not r + 1));
        end if;
        if expected(true) = (N - 1 downto 0 => '0') or done = '1' then
          next_grant := (others => '0');
          for k in 1 to N loop
            if req((last + k) mod N) = '1' then
              next_grant((last + k) mod N) := '1';
              last := (last + k) mod N;
              exit;
            end if;
          end loop;
          expected(true) <= next_grant;
        end if;
      end if;
    end if;
  end process model;

  stimulus : process is
    variable pattern : unsigned(N - 1 downto 0) := to_unsigned(1, N);
    variable owners  : std_ulogic_vector(N - 1 downto 0) := (others => '0');

    procedure check(what : string; reloaded : boolean := true) is
    begin
      wait until falling_edge(clk);
      for policy in boolean loop
        assert grants(policy) = expected(policy)
          report what & ": " & boolean'image(policy) & " policy granted "
                 & to_string(grants(policy)) & ", expected " & to_string(expected(policy))
                 & " for requests " & to_string(req)
          severity error;
      end loop;
      -- After a reload the fixed-priority grant also matches the prio4 encoder.
      if reloaded then
        assert (grants(false)(3 downto 0) ?= ref_grant) or (or req(N - 1 downto 4))
          report "fixed-priority grant differs from prio4" severity error;
      end if;
    end procedure;
  begin
    wait until rst = '0';
    for step in 0 to 4 * N loop
      req <= std_ulogic_vector(pattern);
      pattern := pattern rol 1 when step mod 3 = 0 else pattern + 3;
      wait until rising_edge(clk);
      check("hold", reloaded => false);
      done <= '1';
      wait until rising_edge(clk);
      done <= '0';
      check("step " & integer'image(step));
    end loop;

    -- With every requester waiting, round robin serves each in turn.
    req <= (others => '1');
    for turn in 1 to 2 * N loop
      done <= '1';
      wait until rising_edge(clk);
      check("all requesting");
      owners := owners or grants(true);
      assert grants(false)(0) = '1' report "fixed priority does not favour 0" severity error;
    end loop;
    done <= '0';
    assert owners = (N - 1 downto 0 => '1')
      report "round robin served only " & to_string(owners) severity error;

    report "arbiter: PASS";
    running <= false;
    finish;
  end process stimulus;
end architecture sim;
