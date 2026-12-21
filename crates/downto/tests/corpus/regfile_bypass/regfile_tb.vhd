-- Random multi-port traffic against a reference register array, and
-- random in-flight stage contents against a reference forwarding rule.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library core_lib;
use core_lib.regfile_pkg.all;

entity regfile_tb is
  generic (
    READ_PORTS  : positive := 2;
    WRITE_PORTS : positive := 1;
    BYPASS      : boolean  := true;
    CYCLES      : positive := 300
  );
end entity regfile_tb;

architecture sim of regfile_tb is
  constant N_STAGES : positive := 3;

  signal clk      : std_ulogic := '0';
  signal rd_req   : read_req_array(0 to READ_PORTS - 1) := (others => IDLE_READ);
  signal rd_data  : word_array(0 to READ_PORTS - 1);
  signal wr_req   : write_req_array(0 to WRITE_PORTS - 1) := (others => IDLE_WRITE);
  signal src      : reg_t := 0;
  signal rf_value : word_t := (others => '0');
  signal stages   : stage_array(0 to N_STAGES - 1) := (others => EMPTY_STAGE);
  signal operand  : word_t;
  signal source   : forward_src_t;
  signal distance : natural;
begin
  rf : entity core_lib.regfile
    generic map (READ_PORTS => READ_PORTS, WRITE_PORTS => WRITE_PORTS, BYPASS => BYPASS)
    port map (clk => clk, rd_req => rd_req, rd_data => rd_data, wr_req => wr_req);

  fwd : entity core_lib.forward_unit
    generic map (DEPTH => N_STAGES)
    port map (src => src, rf_value => rf_value, stages => stages, operand => operand,
              source => source, distance => distance);

  stimulus : process is
    type reg_array is array (reg_t) of word_t;
    variable ref      : reg_array := (others => (others => '0'));
    variable state    : unsigned(31 downto 0) := x"1234ABCD";
    variable reqs     : write_req_array(wr_req'range);
    variable reads    : read_req_array(rd_req'range);
    variable expected : word_t;
    variable w        : integer;
    variable bypassed : natural := 0;
    variable st       : stage_array(stages'range);
    variable want_src : forward_src_t;
    variable stalls   : natural := 0;

    impure function rand(bound : positive) return natural is
    begin
      state := (state(30 downto 0) & '0') xor (x"04C11DB7" and (31 downto 0 => state(31)));
      return to_integer(state(23 downto 8)) mod bound;
    end function rand;

    function to_bit(b : boolean) return std_ulogic is
    begin
      if b then
        return '1';
      end if;
      return '0';
    end function to_bit;

    impure function rand_word return word_t is
    begin
      return std_ulogic_vector(to_unsigned(rand(65536), 16) & to_unsigned(rand(65536), 16));
    end function rand_word;
  begin
    -- Register file.
    for cycle in 1 to CYCLES loop
      for i in reqs'range loop
        reqs(i) := (en => to_bit(rand(4) /= 0), addr => rand(8), data => rand_word);
      end loop;
      for i in reads'range loop
        reads(i) := (en => to_bit(rand(8) /= 0), addr => rand(8));
      end loop;
      wr_req <= reqs;
      rd_req <= reads;
      wait for 2 ns;
      for i in reads'range loop
        expected := ref(reads(i).addr);
        w := winning_write(reqs, reads(i).addr);
        if BYPASS and w >= 0 then
          expected := reqs(w).data;
          bypassed := bypassed + 1;
        end if;
        if reads(i).addr = 0 or reads(i).en = '0' then
          expected := (others => '0');
        end if;
        assert rd_data(i) = expected
          report "cycle " & integer'image(cycle) & " port " & integer'image(i) & ": "
            & to_hstring(rd_data(i)) & " /= " & to_hstring(expected)
          severity failure;
      end loop;
      clk <= '1';
      wait for 5 ns;
      clk <= '0';
      wait for 3 ns;
      for i in reqs'range loop
        if reqs(i).en = '1' then
          ref(reqs(i).addr) := reqs(i).data;
        end if;
      end loop;
    end loop;
    assert bypassed > 0 or not BYPASS severity failure;

    -- Forwarding unit.
    for trial in 1 to CYCLES loop
      for s in st'range loop
        st(s) := (valid => rand(3) /= 0, ready => rand(4) /= 0, rd => rand(6),
                  data => rand_word);
      end loop;
      src      <= rand(6);
      rf_value <= rand_word;
      stages   <= st;
      wait for 1 ns;
      want_src := from_regfile;
      expected := rf_value;
      if src /= 0 then
        for s in st'range loop
          if st(s).valid and st(s).rd = src then
            want_src := from_stage when st(s).ready else stall;
            expected := st(s).data;
            assert distance = s severity failure;
            exit;
          end if;
        end loop;
      end if;
      assert source = want_src
        report "source " & forward_src_t'image(source) & " /= "
          & forward_src_t'image(want_src)
        severity failure;
      if want_src /= stall then
        assert operand = expected report "forwarded operand" severity failure;
      else
        stalls := stalls + 1;
        assert operand = (operand'range => '-') severity failure;
      end if;
    end loop;
    assert stalls > 0 severity failure;
    report "regfile_bypass: PASS";
    std.env.finish;
  end process stimulus;
end architecture sim;
