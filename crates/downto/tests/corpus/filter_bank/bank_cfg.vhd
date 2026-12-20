configuration bank_fast_cfg of filter_bank is
  for structural
    for style_gen(fast_alt)
      for band
        for u : section
          use entity work.iir_section(pipelined);
        end for;
      end for;
    end for;
    for probe : bank_probe
      use open;
    end for;
  end for;
end configuration bank_fast_cfg;

configuration bank_small_cfg of filter_bank is
  for structural
    for style_gen(compact)
      for band
      end for;
    end for;
    for all : bank_probe
      use open;
    end for;
  end for;
end configuration bank_small_cfg;
