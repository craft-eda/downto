library xbar_ctx;
context xbar_ctx.xbar_context;

entity req_arbiter is
  generic (
    N    : positive := 4;
    NAME : string := "arb"
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    req   : in  std_ulogic_vector(N - 1 downto 0);
    grant : out std_ulogic_vector(N - 1 downto 0)
  );
end entity req_arbiter;

-- Rotating priority: the requester after the last winner is served first.
architecture rotating of req_arbiter is
  signal last : natural range 0 to N - 1 := N - 1;
begin
  pick : process (clk) is
    variable rotated : std_ulogic_vector(N - 1 downto 0);
    variable onehot  : std_ulogic_vector(N - 1 downto 0);
    variable start   : natural range 0 to N - 1;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        grant <= (others => '0');
        last  <= N - 1;
      else
        start   := (last + 1) mod N;
        rotated := req ror start;
        onehot  := (others => '0');
        for i in 0 to N - 1 loop
          if rotated(i) = '1' then
            onehot(i) := '1';
            exit;
          end if;
        end loop;
        onehot := onehot rol start;
        grant <= onehot;
        if onehot /= (onehot'range => '0') then
          last <= onehot_index(onehot);
        end if;
      end if;
    end if;
  end process pick;
end architecture rotating;

-- Fixed priority: index 0 always wins.
architecture fixed of req_arbiter is
  function at_or_below(i : natural) return bit_vector is
    constant LSB : bit_vector(N - 1 downto 0) := (0 => '1', others => '0');
  begin
    return LSB sla i;
  end function;

  function at_or_above(i : natural) return bit_vector is
    variable msb : bit_vector(N - 1 downto 0) := (others => '0');
  begin
    msb(msb'high) := '1';
    return msb sra (N - 1 - i);
  end function;
begin
  assert (at_or_below(N - 1) and at_or_above(0)) = (N - 1 downto 0 => '1')
    report NAME & ": mask construction broken" severity failure;

  pick : process (clk) is
    variable pending : bit_vector(N - 1 downto 0);
    variable onehot  : std_ulogic_vector(N - 1 downto 0);
  begin
    if rising_edge(clk) then
      onehot := (others => '0');
      if rst = '0' then
        pending := to_bitvector(req);
        for i in 0 to N - 1 loop
          if pending(i) = '1' and (i = 0 or (pending and at_or_below(i - 1)) = (N - 1 downto 0 => '0')) then
            onehot(i) := '1';
          end if;
        end loop;
      end if;
      grant <= onehot;
    end if;
  end process pick;
end architecture fixed;
