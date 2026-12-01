#include "common.h"

#include <cstddef>
#include <memory>

#define CRYPT_MAX_PASSPHASE_SIZE 256
#define CRYPT_OUTPUT_SIZE 256
#define CRYPT_GENSALT_OUTPUT_SIZE 192

struct rs_crypt_data
{
  uint8_t output[CRYPT_OUTPUT_SIZE];
  uint8_t setting[CRYPT_GENSALT_OUTPUT_SIZE];
  char initialized;
};

extern "C"
{
  char* rs_crypt(const char* phrase, const char* setting);
  char* rs_crypt_r(const char* phrase,
                   const char* setting,
                   struct rs_crypt_data* data);
  char* rs_crypt_ra(const char* phrase,
                    const char* setting,
                    void** data,
                    int* size);
  char* rs_crypt_rn(const char* phrase,
                    const char* setting,
                    void* data,
                    int size);
}

static constexpr char phrase[] = "Hello world!";
static constexpr char setting[] = "$5$saltstring";
static constexpr char expected[] =
  "$5$saltstring$5B8vYYiY.CVt1RlTTf8KbXBH3hsxY/GNooZaBBGWEc5";

TEST(crypt_rn, sha256)
{
  alignas(std::max_align_t) unsigned char data[1024] = {};

  char* result =
    rs_crypt_rn(phrase, setting, data, static_cast<int>(sizeof(data)));

  ASSERT_NE(nullptr, result);
  ASSERT_STREQ(expected, result);
  ASSERT_EQ(reinterpret_cast<char*>(data), result);
}

TEST(crypt_rn, unsupported_scheme)
{
  alignas(std::max_align_t) unsigned char data[1024] = {};

  rs_errno = 0;

  ASSERT_EQ(
    nullptr,
    rs_crypt_rn(phrase, "$unsupported$", data, static_cast<int>(sizeof(data))));

  ASSERT_EQ(ENOSYS, rs_errno);
}

TEST(crypt_ra, sha256)
{
  void* data = nullptr;
  int size = 0;

  char* result = rs_crypt_ra(phrase, setting, &data, &size);

  std::unique_ptr<void, decltype(&rs_free)> allocation(data, &rs_free);

  ASSERT_NE(nullptr, result);
  ASSERT_NE(nullptr, data);
  ASSERT_GT(size, 0);
  ASSERT_EQ(static_cast<char*>(data), result);
  ASSERT_STREQ(expected, result);
}

TEST(crypt_r, examples)
{
#define TEST_CRYPT(key, salt, hash)                                            \
  do {                                                                         \
    struct rs_crypt_data data;                                                 \
    data.initialized = 0;                                                      \
    ASSERT_STREQ(salt hash, rs_crypt_r(key, salt, &data));                     \
    data.initialized = 0;                                                      \
    ASSERT_STREQ(salt hash, rs_crypt_r(key, salt hash, &data));                \
  } while (0)

  // SHA-256.
  TEST_CRYPT(
    "", "$5$7XXVmMRB7rc1a..e", "$AKly1P8RCIYOr13pkVRXaSQjx4.SO4yMuP6nl1FWZI5");
  TEST_CRYPT(
    "4", "$5$uXkzkUHyTNf/Ap.G", "$k5HBFOzj0xwpmxTlpAk50GqHSeBgZSmyx8MZvH1zusC");
  TEST_CRYPT("sL",
             "$5$oAiZXmTcV1Ge1DDv",
             "$0mh8GNEMsmMXlo5NT2IYZT/SVxnzU4.ZEipVHdwFNU8");
  TEST_CRYPT("BiL",
             "$5$j9jE2MFAEVZimpmQ",
             "$RN9QJEGpj7G4zm3gpRQl4HwBeinxEK1Hr0lu.giy8I2");
  TEST_CRYPT("SmBC",
             "$5$UQX.LmFzp1UukDd3",
             "$kLF7lDQmP6kN5sQOD616nnqzOzO3f1CRgCNhd5R0zbC");
  TEST_CRYPT("XmMEO",
             "$5$HGgfyS5iAetAs3Wu",
             "$9tAnLMc4nHqgZQ0uBULR2nfVfxT0kDoRuVEE3B1YEv0");
  TEST_CRYPT("hmsMhi",
             "$5$5itDnBzbGURT.8AM",
             "$NYAU0g42m08IzTPz3PP7Q3UWf8cBRkwBav6top/Oth9");
  TEST_CRYPT("84xJO7l",
             "$5$ckigpcYuuuuC2awG",
             "$F27SXgn.QhjzBouqFmE735BQ49kEB8Ik2u2NurLnKp5");
  TEST_CRYPT("tHllu0TG",
             "$5$Q9Nd8DTjXexzlgcc",
             "$Z4Jx2pa7pNG6zqkULm2hphTCy6kDks8ho6GteEBq6s2");
  TEST_CRYPT("cL8T9cneJ",
             "$5$wFWdhqVaf/34/dMW",
             "$PXOvK4nP3YaEaO87PR1YyNJuXmiOh/9UMDv2Q/qe8uD");
  TEST_CRYPT("cC9RFGEiQk",
             "$5$kEg7vVf3r4f1dZgy",
             "$4.EwI09H/aX0fd6S.gUKDSXsOWXp7zxSP7HBhSpYBY.");
  TEST_CRYPT("WfXwWOXFi2u",
             "$5$PH2ADJz.bATrJOcF",
             "$prma4LQxnUHwN/QpPdPo8/liog/hHPMNf98o.rVdPaD");
  TEST_CRYPT("6UsNMtrEpIEx",
             "$5$TZL8nZP0fUsn5XEY",
             "$LkhUDjar4N2XX9cXcIZPMDrPeahW/Qq7rimlKBuAqS6");
  TEST_CRYPT("J03RahsuwEfZz",
             "$5$oh8i1RQNWyyR27/v",
             "$Yp25DCqvivSkM9Odcz.VlgyXkHpEGRT6BRjv3D.I1T5");
  TEST_CRYPT("zJtnhXFZqSfWPu",
             "$5$SMEeHszAIICbL4xS",
             "$Fv7KBdRu.hvrvvkVVQ3OtaE28vmI5LP95ceVVrzB2E9");
  TEST_CRYPT("TaXGg2yEQfDCtiq",
             "$5$KinKEJfZzwnc/.TA",
             "$82hVQ4P44XSXJR5zD7SeZmQlt27hmh/0bvDN35FgkZ3");
  TEST_CRYPT("4xabjcsJW6QZC79f",
             "$5$hqZ1tlDP6fivvSpa",
             "$uSbwY8NjKJ0T.4WxBzgeuDLqk2G1/l.HgQ3gNGiZHg2");
  TEST_CRYPT("fn3RmY0APlFUoGNks",
             "$5$YF/T1GQ0UDOYFdVg",
             "$vdEgflbjypeLN8SZxhyf9F6.8uI9SoFp3YpoDZh0hbC");
  TEST_CRYPT("KLgnDsqRogFqszLjh9",
             "$5$ytQWWxKD3lsUN0p0",
             "$K7bxAlOeZ0tg7abFo2SxPhB1A4e8MKTD9.hWmXOLI71");
  TEST_CRYPT("jjjPb8eR6Q5MZp0YUkx",
             "$5$mCwngn7Tl.nKnQwV",
             "$GTNeTZBtrtPf/GCmFJPxr/4yQVOe/cLwOB2XqkYtvb6");
  TEST_CRYPT("lXNRmfKfWO57hBdYU1B9",
             "$5$GddOKKPnPuY8rttX",
             "$SICRyTaxFO4Z0gTkq8WjyYRVhy5epRLy3MklA/Mtj52");
  TEST_CRYPT("sqKwT0oL9rSXNebDhi0GW",
             "$5$5nY/hD1GRQbvzvGU",
             "$hW/HvSniXCcjVGrOj0Miw/EolPQrI1gcMWNu1Vh1JG2");
  TEST_CRYPT("kDKvobRPFmgZAWYUET5qJL",
             "$5$A/lu8ChkTVj7r1lJ",
             "$6Kjuwh4riWMPAQuTBT8ho92LZ3ruUYn4jBABZwDEbqB");
  TEST_CRYPT("sHi63UUEuLe5aXJExw3P0KH",
             "$5$xhN6Ef06w6p2C7Ps",
             "$uKuaufg0e.6QAUedspJPy50WbKdDJNf6vRVzYKUnQF4");
  TEST_CRYPT("X6DPUxuKmyBgSBjL88qRnpgc",
             "$5$yks2WaiOvMXlTr.r",
             "$U1i/MjCwsSjHUCpzseo6H8YrSDo6nyGbfr96YK5ibM1");
  TEST_CRYPT("ONw1aUW7hftGwWZxfrIavz6hM",
             "$5$gTZ.Hlo9qEyRpLyQ",
             "$GRMtigrWwfaElOYrLbee4UiSdMWq/7FgfmCVlWQ3Ti3");
  TEST_CRYPT("yLU3adiKxaJv7PZybLIWSjtfb4",
             "$5$SXCFmyz.fwvavcT3",
             "$6vpzhbW5PhtWVgDS1vbo79mMw75LLUEobgDhsvV9nkD");
  TEST_CRYPT("eVyjDHtdthLGmFVhtfNRfkDVgIO",
             "$5$3RH6wyJ/56MjTQKq",
             "$iP.wcSByzINhRdBJPwTeFtqtq9WTrg0B807Pa7m74/4");
  TEST_CRYPT("Pkpi6aguWGofhwnEbwTwbdKFtB3Q",
             "$5$C6opybtyqzmmNCar",
             "$R8f/m5RHPq50AhXE7zg3Qf2.KCZIpbKueuwFJq2N308");
  TEST_CRYPT("q0jHtQ3BevUHFcpW0Wo2YvcZ0Y3b9",
             "$5$oK0Zjey4msT0wIOc",
             "$AyMROoEnRSIdAFndUwzR2lc0H4IJMrocXQOXYMefVC6");
  TEST_CRYPT("wZu2bKeRfNt4khlDY9BEkpsrSdgRVn",
             "$5$AO6hVanepFshbaM3",
             "$0s2jlU/P3WKDkUDDBOHucOWEaEYZ2BDllLH5mfxSgtC");
  TEST_CRYPT("bFhiTRJzcWgLTFrfEUXErs3utey5jfD",
             "$5$vYQSryN8GAIsCOwX",
             "$wKXJhdVxPQbANq.D3emk.5Cusy6rdC2DZX3Lzu8JxH0");
  TEST_CRYPT("UcVUzljpygNnUpS7X47kohzCnhjDWUtA",
             "$5$kX0siFOIPRsQtQ7u",
             "$xH2R5B/wPGlf2v3KLiZvhZpkeI3LRxvyPC9Bt212oF7");
  TEST_CRYPT("0eFzi1BUih4qf6iIqcvj6EC3WqoXSHvmo",
             "$5$Gh/yGFga.PXVkuLK",
             "$vsytMr.i/a49pOONljvWmmcNRbUuSwBJndiU01yYxf/");
  TEST_CRYPT("bHsAMnXWZGhrc2KYZUNwbUldPHimjbSFFm",
             "$5$BXVe/T40hKkyovA3",
             "$WHBiebLIC5eQfMZfgjlnXBunuf7Y9tUM1OnNDMXiE3.");
  TEST_CRYPT("kctv2cgbjSWe6OC4P3ON5YwzIpsgohJcyov",
             "$5$kHwKYR7WD.J26531",
             "$izXJT2tQMWqRfBzgQ.D3NANi4wZVdRG/HU/J3lMGCV3");
  TEST_CRYPT("EbnuuJDYuotHIkwLaBhIdWEGux75XMsvFykZ",
             "$5$Y7kK1/khjz8PQXc8",
             "$UDRGDOE0h3rsjkgVKJfk1fFC7Ki16Tk4ZhUX7YyNel1");
  TEST_CRYPT("Z7FfyxYwD62PdQ9zhfQ2aX1PbBeDCQBimsBGP",
             "$5$TG9xTgyEgaigADVq",
             "$HaQu7wYwbU4iSNj48iQHFARmh9IjMECbsUOWZ.4j84B");
  TEST_CRYPT("BW5LaJZziTfQpAbxD3X1k6MleO3LlxJDshyg8V",
             "$5$vYRofCxmPVOKJRCz",
             "$g05SyHa6Ht4b0M3mvhmPmtcbFVlOa0Y5hKcXDODPR23");
  TEST_CRYPT("PeJk2zWBQMXBruIBEq6Whu2fbw2D7kWEcgzLULJ",
             "$5$JR5xWKpBF8lNkBB7",
             "$XbOmLEGxCynSsWJ5rZvZNkGAt.mKv77S1TUKIQ9YhO8");
  TEST_CRYPT("scU75ngT8nW1y5xlLYcX49gZjucffEcCEkLjSPTC",
             "$5$/pPHK6s1l6/DiW9G",
             "$EXNvZksWZXRQ.ZZu.eSe6MR37WaGMbwffMF7F4qP5y3");
  TEST_CRYPT("RdU8Fj46Dvyf68KkCmajYoZTbJe5hejTDxlxgzyyn",
             "$5$pdg6MNHBZBwtF9LJ",
             "$rvDC7I6yKx7TMTwMDyDlnPpY4PUg0TRSZRMGkDQLtE5");
  TEST_CRYPT("b9khaAiR3wHAuriS2L5RSa3G21IbNXJVjrchgIgek6",
             "$5$/dvg594k2P8BhYxN",
             "$cFXKiToIJO6JH3BUIWQnYPv95K9eybVv.nRLhNtUI3/");
  TEST_CRYPT("bni4m7wROBNkmmhW46YvtARmY8FMfcyMSoBtU9koiog",
             "$5$71xc05cxsQIQkdF0",
             "$TBtVN0vzKoT0ld5xee2e0UCK2VYFtOzPuuNdQ5LUbf/");
  TEST_CRYPT("MvuAf9EbMJxkFPsYtanUDnAJGmV3ozhnJr1awipjjQte",
             "$5$Xw41aQ7nPSP7BwLe",
             "$0eKkBVeuUud7O05y47YgHqYOP1T0AaBaWSncX6VvpCA");
  TEST_CRYPT("kIwzKg92jpb7l2Ao7zM0LC7h0ODC8otDkwryJearc50Hb",
             "$5$OTfNs2z3ACRCKR3W",
             "$JlCAshWJBI3hr/unJanZRMfcag0lDU5ChImt6EOR8w9");
  TEST_CRYPT("pNK629Momy834El5ucfGmbtmGbBTiGxbLjfSRboI0HFnpy",
             "$5$EbiHtKvdY3Ol8wZR",
             "$81HS7bpK7WtbnDezwv/qHfLPtcgPxxpxyebi/bSBC0A");
  TEST_CRYPT("ZgTkPYfwrVIRle7NwYcghQdNDNkBPHkbJx9wh1xaViwtNcU",
             "$5$0qSw4O0fLohr0cKB",
             "$DzKkGfCGHMgFO3NzY1x4Bth86anfCliUPXjzOncpCU1");
  TEST_CRYPT("9miZWm8wrcbpkipBAUwVhCLHxBMLRrUEKqtU8WTmdwIVqXpW",
             "$5$73sNXj.SAAueriOB",
             "$XAuRzT2mQK54OkV5LKEQU4Hc9JA1smPd5TnKACRr0s6");
  TEST_CRYPT("XcfkD34vEeZhz7DiKsWlgzIaiDincMcERjV5NRFcYCA8IGaTF",
             "$5$OpwAAqBOQ2R1sJTk",
             "$d2KKbMEmMJejR3.R9dQeu.kDSZkth8OuMWVK.EnDJb0");
  TEST_CRYPT("AxtTTpJ9J05Ete0yxZRd3OwYjj54dzlROpMGvyhW97CmQZlSU2",
             "$5$uwCjPCwdNuJINUwU",
             "$ufw03NvLjLqarRHn3wxmP61zAgAjC2PDbgvRMDoqSD4");
  TEST_CRYPT("TgdHOur2vqS338t3EYJgw2qns0zMcyM6jqKUdxfjVgshgIP9yBR",
             "$5$RramSKYbsDJ7lHW8",
             "$NVMQAVNBazFOoQdruECxZx6nO86d/nioz0pBky7Lmo4");
  TEST_CRYPT("nWTbBBN6zkHxPwclOIFuHy2vcj8FnqinpC96OGIMwSG74wOgbsx8",
             "$5$.iNEMf.y5yt/j472",
             "$er4mGqtv7gqaY89ilB8kka56ZGXAWhZY7ASPa48cGQA");
  TEST_CRYPT("JTSJvtn76eyMFRgPPyLv59PDD7zDdkmdGdqtPmhMPiH82Phb9qUds",
             "$5$a.blg0v02vW3xb1o",
             "$fM.ELXJZRiqybrZNF6BAu7Be88EXt8sr6AT0TVz9wG/");
  TEST_CRYPT("FpOrCjnPseBQKAh9y7obIm7pcRVsXB8muBXtE9cpc3Vei5QzGK66s5",
             "$5$IGuFN8dBq4KL4h/l",
             "$dlQBQYIb4fIPA70AgPToKcQqwbxH27Q3YaBRy.UF8y9");
  TEST_CRYPT("rBAYzm5IxfWyYqkDr0qq2TwMZvYpNswGjY5P4IjU9hjyQOELtdFg5iy",
             "$5$awWmDcGGPpJ6.Xh/",
             "$0u7Oszs9fGhftFoqgFvk0fY.VQcGutl7JlaA0RY0il5");
  TEST_CRYPT("WmSu0ikjovK2OdhdrafHDXDdDT5yp90azoAtZTl8YgIWMYetvm9UA2NY",
             "$5$fUcd6xbHWGDzB17b",
             "$WGVWHiC9fMzB5jfwlHerDbKxbnyPtsJBHSC7GptfBJC");
  TEST_CRYPT("JGHUAIXHj6hOfHoQHXKwXLe8xRqBeyYmAlvv5uVaSHaPemc11HoXz1DRu",
             "$5$9N.AsHLAj1a7yCgq",
             "$ocrp467S6VGDyFq68zBIoq27CE2X8PY8gmH.J.sZ3UC");
  TEST_CRYPT("Z7uyQjOmGu21d4QPcJehwNWxZkPgRSJTQYs5LbNRZ5zivGJIxgclMfrbXJ",
             "$5$2KSnnp6rgAfFnKUq",
             "$s4o9WBIHaDAKnRp7eXghFWUcMFYHGZfMdGPNJ9.cn08");
  TEST_CRYPT("P36AuX8bOFbjuxHaLtYXwX1UpNKEc5PSluMMT2hpbG43sDHhPhjTGxQzXAF",
             "$5$dY3dTvhk03OOHLRZ",
             "$FqWSDcviw.koS6gFUbZxwtuMTBqLVnUSEr.LWp3rQRD");
  TEST_CRYPT("VWHVibtkLRGUz8ioDjhcxdwfLKdDlqwWZ4faJmSj5lZf30XKgW7JMfXLHE0G",
             "$5$eUHxaUIR2wwpQZrr",
             "$Fww2e6/zoeDTWlPDBn6sXNpXePWmoNNFK9lyv.pQWa.");
  TEST_CRYPT("7qAIgs1wYmdk2K3yl3Lm6BgbBKFgNGWXCtDaAacp4dLaEskENtBgEJ0rrj07W",
             "$5$9o3vWQyO0F7qsJpb",
             "$PwyxJKzMSqH.VNzpPO.z1H34TGTHpTusF.FGi8chmv9");
  TEST_CRYPT("VmQTg9lNnH5tf1x7EV2ifYy9UdrcPmv1G2EPAGzw1nZUHiYzkuiF1JBWw2SjyM",
             "$5$L7eV4rToFSYadzOE",
             "$olmF21Q4JSZXMbLD8fCBQA3.4rvJpOfvc4HQbQJDyK8");
  TEST_CRYPT("XaAUfiRwiJ06ZtUFnewOazliJiJkaPIAp9vZQGGOFOHzNpJxPBuCR96AFBFUjxd",
             "$5$EWanGSU4Zl1T4qPF",
             "$./vwzSmLaOBiZ1/.E9nSsc/ikYRXfO4KUyP9G9/W7z6");

  // SHA-512.
  TEST_CRYPT("",
             "$6$mfq2p0FnRvKGQ5/F",
             "$lzgdWnWKb/5g/NauFOk6xUBYE0KWLLOA/"
             "WWXU8XGdPSurWarisqnDGxQBv.SmfvzRADwF3k9InkTMZp6ieEy./");
  TEST_CRYPT("R",
             "$6$ZNRt/aU7H3yFn9Zv",
             "$2cDCdCe.ja/eq6W7pftSqa6O/"
             "un1VfhSETY1xFov2J4LcXnkQYI9TLNNhGiCXXudIqST1zwsEcj239ghXTgsd/");
  TEST_CRYPT("pd",
             "$6$SodhEPJektwqfUIJ",
             "$8ioqnDeT4t0NDvDCyCRWQrFMHhELgwkZBpuqef59zZ2lLPm7SPOE2l/"
             "jRBCcpt65.h21.w67XGPkvRDFWUZGT1");
  TEST_CRYPT("QaA",
             "$6$UTRQXU9Sv.3Tlo/n",
             "$BUnJF45X73hC6OS45hS6B3y7bFXXBWEWSml."
             "qQvb2z3JwgeOsz6IVtAR5y7o7eZmF5.B2s723FgCiPIzd7r.Q0");
  TEST_CRYPT("Zu3U",
             "$6$9.G17Jyl2XTMGReX",
             "$/wHuiZBqUsFt.rx3HsLHVU/CjE8eStCh23aKip1nRjz1dGv17Do/kwBg6G.rr3/"
             "4uEdyRASMqUJCRWPU8rlA4.");
  TEST_CRYPT("gAbW8",
             "$6$vkM44b1rFVpSlZD8",
             "$nwd9K/vrtzukeHh/UuT3khe.x6cIh8scd4aOslOjwYRoZ6PP8RfptMW7gUa/"
             "thgDIAZQRfjenlJxOMB9cqyKV/");
  TEST_CRYPT("AH0QR3",
             "$6$895DOv3jlIASuVG4",
             "$IwBtMLpTkhP.."
             "SQ1SPyuVJhfzLedyZpgn10iWmNvsUlH40jdUEB7b1bXMwlmoPaVVvIN68bT4Ce2ko"
             "sLinkIY.");
  TEST_CRYPT("ogZRJDr",
             "$6$NttJsE0lah78x.JS",
             "$LP/"
             "dtJlHkhDG6bvhw9zvrPufdEzY3s8VH76yxIj0vm7wLOhESxdNoU8hkPBJpa8t8RMh"
             "uvgQQYcniXYo1v9ZM.");
  TEST_CRYPT("uWQHBFT9",
             "$6$Gvi1a/z44niX233y",
             "$U9vIkCVQkhZKjMQFovSJ6l1Q5adv."
             "l5WfpXcXbUbC4BdotxPsJHv30UDCCySZYsPnVxrAR2DoHpwQVF6qsBVu1");
  TEST_CRYPT("gL6kaMFV4",
             "$6$R7h/XtBAJJJ2j0wq",
             "$ymHLl7QbZnUUMOU6uwMmiR8DMHpM78PCXXSMv8JfzVc18Ae/"
             "H0zb60Kxln5.iJOne4lzxzHtvhOawql7XlL2S/");
  TEST_CRYPT("pc1PWD1vSE",
             "$6$Gu33txzA3sLpU8ZG",
             "$662v7aMqhHT4z9zmphM0PepQfIwCdQBDpAOXCopsImCfMT537VRT9SgI5refW7uT"
             "kSZ2Z47CM/bAUnYejOdMs0");
  TEST_CRYPT("n8lhfa9yIAq",
             "$6$VuWsx0ekQ8keV5Jm",
             "$BNAdbVbmlho3Tpb9yYo6F872s7SiKTQg1."
             "oZFo7dKNnJRT6859P6q01JFMdcK6lPD5u2HeiSEoYHwyaCVOuGz1");
  TEST_CRYPT("39YVq0aq0bc1",
             "$6$xM/1Utkak8uOv8/3",
             "$Da.aKJCROollPy2Z03aeW7NtwpufLG/"
             "026iOeZgqGSxUi58ve7QHKiFoX1Cew8Vmmhyxbo71Y2TmJoY0jf3F50");
  TEST_CRYPT("yN63we9QHMTFe",
             "$6$xtG1guxyXmD0GlO.",
             "$OAc1yf/"
             "AoSSIs50bOpjRaWU3STpRa3qKs3STUjG7Zy0OQxuh.kfbA9dCLlxhy."
             "WNVFcYiizuYJ070E0rDOv3d.");
  TEST_CRYPT("ShAdDNqrpfwMKZ",
             "$6$TDbP/smv5CG3ojCV",
             "$Zrozt.yClVvs5eipiQYvnLcgMzJ7s8Bp.MxoFrxcwD5e2ubqn4jlk4PQEwvQuo/"
             "yexncwn0yVlXEU0WDAJV4z.");
  TEST_CRYPT("KQdLY8fODbdIxLH",
             "$6$PhOseDcUwF/y5SxM",
             "$BZuC6iTziIsylp3ffZJBS2X807BEo/"
             "TQCGkVZO7IxccNss1XIkOiBpXnNZGibKLhq3y2C4L1lYEOIZ/XgLdZt.");
  TEST_CRYPT("K8x7psCL3uB83agb",
             "$6$4K8CoDUdijvflAgk",
             "$vsFzuLGYhNwaUkWMFV2C3tYo4/K9uso9ycZ4j9Ls04DONQh0c/"
             "Z3kEc9s0joTu0rCWqDu1PSz4OvPXIWHehWL/");
  TEST_CRYPT("cZiGBtOuXZEXnMfUr",
             "$6$0YNLCVys0kiFaG.4",
             "$X9ang4PmmyBpwX.r7tEPfh3riyOiT2ngilOPuv9/w7V4I1IzEyjmS9c/"
             "1b1SvD8zcTuzfdSkUGHF6wN0iGNuV1");
  TEST_CRYPT("cZUZVLwG8YpIEHRYFS",
             "$6$LtzTdAX1qAkbRaea",
             "$L1qbMQNKGJxeoXjG."
             "SWBuwE5hbCpjYnOLt13r8s9HiYllZXF59O6kHjV6sbkvFrdVFKopmbw."
             "gwdcoaNPnOL6.");
  TEST_CRYPT("DEiAvX2faslqVz8dmAn",
             "$6$PTf4DX48B92ntNIT",
             "$dCXc8aIksYLdmB2Rpt44WlTos7v/5UD3ay97JoKvJmvhWBJu/"
             "e6vghQVhgeXB9wvMPIFrJRkATNixse2TkFQp1");
  TEST_CRYPT("zergvaNB6ZKiqf8mEroS",
             "$6$2QHayGN2bx6n2WgZ",
             "$GSEUi/"
             "58jcQAH8ENRyEEbgxwOCadPgzhB2tiIKWCEAGeAeciRAx5JT.2EeI6fwaE1Z/"
             "rURynP96/7E52w8xte0");
  TEST_CRYPT("Y6UUDCidm1t8sM8VwSBg0",
             "$6$H/lOwNevWqurqHM.",
             "$lKU34oCVGgPJox2yLt."
             "8TZ0o716ynGK7Zr6qUVcb6fK6q6DqdmIgLTTofr31eXdB6TrhnNMF8AudeLKtMkjX"
             "t1");
  TEST_CRYPT("utXgv9tgvEanq5RQCr4oRO",
             "$6$q2YKQrQqJ5CAI3ng",
             "$H.vkLYHska9pYyaYDlw6ej04lGzd11F."
             "5G5XqwGVwK56VyIzqfnkl6xpS4zknkS234kikmMatlFyHPCwLCZiM0");
  TEST_CRYPT("xBAWRQS84md90exYSZSncxi",
             "$6$WND2TVU8YsBd23IA",
             "$cwbg4juign4NUkr80B3B2M.20LsVWXdmovhVN9u7n5YX3pLFid."
             "wGGaW0RgLchRghGyOlzluVvtwCyV03Z743/");
  TEST_CRYPT("AevsGlDNaYJ1U19BwTOF2YbX",
             "$6$z1h1FzasHt4InTVw",
             "$Bl/aH5msiIYIukYkfzxmqjsxsVoGOMN.RxdCuzpCe7ELx9QaJPa5QMcOkJj/"
             "bH8WFpHRDT4nbY/Tvqac86J6O/");
  TEST_CRYPT("dP86ohNlswN3SJNduTipwkwpg",
             "$6$Vargx67kDdTXkKL6",
             "$6FsO7e.oYPPtstVbx/"
             "ZLrubqyUBkceZu3nMVuldkkUhZ31vikETelRVcb6SqGr2CNMhdeILH6kYLWF0WWev"
             "qD.");
  TEST_CRYPT("McPchQvI2ndx0pmV0wdQUPGoqc",
             "$6$.6P0YyFdRDvb5HFI",
             "$cFgrAwNSNIksOofeHui6GojfKxFWJFgz7O4jYieTkY2izVR1T2sS4fOCwWBhbY92"
             "14QPHuZEj7Sm3.NVjPmPc.");
  TEST_CRYPT("cAA1w0A1Hbz9yR9ypiPQR2FlCtD",
             "$6$OQ.XuSltvM1brmc/",
             "$uWccwO0F8zY2c/UcWaJ.FZl3omckH7I1.Pih.CvRXYS/"
             "Wncl8m4gZm18VjO.VRCeKhF6H03C05bTbboIufwzA0");
  TEST_CRYPT("wtJanMovSQdOZ1bWMqdEQdTgOy3V",
             "$6$CJtx9ZL3WUtPO.IS",
             "$dkWUADIlfIs0WVa4w4dhjxn3zunFm40E107zy5hmGn9iDPbuFIcZ9iDtGdqlSLJi"
             "x.by11rsg4FBAgKz1eZaD1");
  TEST_CRYPT("N0tYSjbUMP11nKdcKiAjO8YwM2ddu",
             "$6$oZwY47Y8ywozjIS2",
             "$zYsjtH1rcMCuH/"
             "qr2FoSOW6HFO0uGyy9WQ8mGCQsyoapNFARwG1cuc9pEjXmyvXwRxE0RSgX9iZ8Kpd"
             "qvlnY.1");
  TEST_CRYPT("iEsos8ufraqyOLFc71DWcBeFQkysxw",
             "$6$PCLcl//bs3YrL8s6",
             "$0h0hh8AhCy8XTDgEMWEXB/YxlV/"
             "H.glwHy1fI4mc0zikkBhGMPtgXWmxm8j7io9WMBPqHllkAsxIQgLna0AYT0");
  TEST_CRYPT("asXhRNm9Wo35dv6xDmbsbEphMFUWq3H",
             "$6$jVS/2e67UieSdLju",
             "$45cAUyicuGBgtdUQl400b29/bkcmzjA1IK15.iW/tG61tvtO.3I1stFSXC4/"
             "xAT2p4ILbv62Om0D2kBTANtNk/");
  TEST_CRYPT("Jhj8vr6hFP895rBkHe77pcFjCpkxauxJ",
             "$6$59nXeADYcZHA3Sjn",
             "$D3wEI/QSc3ieeJHKoVRE2bWl/ikB6RTkMsrzqltcCAz8ygypupcssPWw0/"
             "xtd1pGs8a4KhUcj5DYJRQt3Hiof.");
  TEST_CRYPT("t0yFSqvpvwjtAQtINrfgUAZLbE7acx9bO",
             "$6$w0k68nclyv8HJ/Qv",
             "$Ku0j/AJGLNOk2H/"
             "ckSRKYSedFTUSCKnKubdLYf2czaCtCe7s.tLcRrsMDRaJ.TXj0qDg8JwGI9kW."
             "CBurZd/71");
  TEST_CRYPT("T5zFfgshwEESsndGDBTNb94HOIrUOFuxXo",
             "$6$ZMEZ8xDtAE.Ahnee",
             "$EI0Cq.F4nMfC23."
             "UbkC2a0YHfm1MqBy5B3eHzxYGILLnwkO7xO0tP4kixntSNbaIk12sx6mGux33h7LK"
             "6nFph.");
  TEST_CRYPT("4Eq2BgZ8Yaj9WsQPbI6p0HExkoNOMG2yeZv",
             "$6$Qo.hJCmg9qL7o6yb",
             "$qWQQdZTYAZofeBJJoJ4OgMc8FrkFIu0pPD7E77RCLAJv7qsP3szopBXXp3BlH5JM"
             "vMJ5uEbOs4ii2aSWcZHXl0");
  TEST_CRYPT("ryZGA7rJinUdorOfAEREwtBJXiu38Qf4l1ad",
             "$6$ehQPk1ofAGjd19B0",
             "$bOyx1qy4xcVs/"
             "KEsI5GeYMzx24jjqd3DtIItEJYyTU."
             "DjYNlOljt2Vg2T4sJlcxXxY2QVpdI3f3mwD218UEA.1");
  TEST_CRYPT("uk6sRtOW3R0AWPVzovL5M8F1lh34peWoXbzS5",
             "$6$j1wT3kdCrbKAsjTn",
             "$yHlrXZZne41nj8maA93C7a6QORk5jqQKUZKZVJcsQSwSfOB4.zoCPU.VBPUk/"
             "x32IRyt8cZYL7HZz2n/NMvvT0");
  TEST_CRYPT("S6Rrwc3MSwZ7Euhdi4B8TDZYaOhLcBONBmZez5",
             "$6$CUNenV.jfmot/S1P",
             "$MiXfF6nW6TpOgsYamq2g356xQDIJMcdiHkYMJjPH34JgU0XayLcu1rlaaNt53Yeu"
             "Cysui7XOaVTpz58y4Jjsn0");
  TEST_CRYPT("Flfn9voWXicQOFVWmBSdngd6VMkGh8S0lK3PPBP",
             "$6$WDwd/Q8ZYxSdG8P5",
             "$g5D575ebW27d19b5EhyJo9pjcXJp6/If6A/Dm/M5f0Asf6BcN509bIpea/"
             "k8XB2jPJOkwxBxn4UFlels7BrNY.");
  TEST_CRYPT("jhEETQTpJ2LsypfWBecXpYB6j2MUb84PjCtn7BRY",
             "$6$Q5OQbVdx3qx1zCZ1",
             "$1Ed3CaiK/"
             "hgYus7ZZM3FqcLKK4yG0ejVOcqVflfCMbQ3pN2SHM9SjPVnkM980g9YRhZ/"
             "5XEEwPPtmO9F6Udo5/");
  TEST_CRYPT("WPS6PHy7sPnYd6lKXokpewrAY1cFC9PabwJOd9UUt",
             "$6$CZPQC9r0BonBX50R",
             "$TAdIZ7xpMRb7oGWhUVx1Sr0hpgKbN97QCsLMCMARGw."
             "tP6bix3Tk16xufKwM80hVEihoGcoIbii1TTCA0T136/");
  TEST_CRYPT("eKM69x7ckSlmYmOVbmt0knUUAg00vU4ZmvIDgzXQQ0",
             "$6$LH9aZsqzhGeYJZxx",
             "$S6CcUhOAKrchCvPaINtz3v94iLFMuYBgzC2YP9SPCfOtoZhXwFxKMSzma92IHfDr"
             "WNDTImpJQaVXvzS09l7o2.");
  TEST_CRYPT("dZZwPviIJ5pDK7XbnSETG6UPO20tHDa4PysDp3qRE9a",
             "$6$O6CLuufSOxmO/OH3",
             "$r/lm2nygSmIR/0ET514tCik9t3GQ0FjCTsWp/"
             "NQBS3l6gKR.MEjQqLU948C5wyQSI3J/suJZFjUJ4IFHp7yKT0");
  TEST_CRYPT("7sfOXWEntTZGDyWGHcBAkjIlUlKcxcRPaQhyP0h5Dkwr",
             "$6$E69ypDj5nQ.DfxLS",
             "$UtETLrErC6da0yc0H.Pvs87kU9I1WagXj22snpnZm2GtlysrrUUY3Tm9CCRD/"
             "fmW5ghvZXj73fkSMhKjaI7q0/");
  TEST_CRYPT("4alYzNGAaoXZcb1mrRdO1XiK5TyNZGQHYqFHqj8BmNl7u",
             "$6$odJVOIORRZ5mPOFt",
             "$83iMe6O4TjhTmuDsXv6VVNc0EM.Bw/8Zv64NJ1e4nAt6/"
             "pOw2ir8HNFOAylWdDnFQDeMJvK36eosmb18hwM3t.");
  TEST_CRYPT("05dex7FjN84XELGJFEkqUyRj0zGUeg8L1ptW5HhaPrTFmk",
             "$6$WMeGKDUUbgWpBXlX",
             "$XHGq91hevGz8VwbCoG4234hOzIKLdRPfGQ6/"
             "riyUiPsBZtDnFTAATZag0fpCcLD4280d1BQJmyc3Q6gP0QIId1");
  TEST_CRYPT("i3Yjrehzd2n6ro7AQnRMvHvsoLs9y0Cvk5HNdMeUpAM5FXv",
             "$6$.x/aYQC5.5LX1w/E",
             "$Ebz6tAHTn/PXGw3wa6SGb9alQg5iskylyvBt2kgzPtcWla3D9AeTxEbk/"
             "UPheaE1CYlQvWqJKJt/JWO8ACkqN1");
  TEST_CRYPT("2jEdBjztdAv9l2aSzUSmsA5BoQ6p2zzWUzgpNzY7CvBuZjs4",
             "$6$qO/dvWtfI2LQ5w/J",
             "$eb8bJ.pppeJDomQm54m/xni6tgQSCs0B2040t9GIUK3BUr7M/"
             "0Ygjs7nBjVNTRsiF38bF4./j/lhhwY2BZmTi1");
  TEST_CRYPT("dqAnp30wb4tdDPUl2lVTb3ZI836fJTxKafK6GoVJP7mPtuqku",
             "$6$ZLzEI7R8oS3IIu6Z",
             "$greVadq9ZuPEjDYax1IkE7oy1EDMfI.g/"
             "0y89NtOjUy0ouLkmMgV6AY1W5GnybMbrJjiPiqQkVI/KjzSl9/Nv1");
  TEST_CRYPT("2qIwaSbi8FPHng8EFJSKGS45xc3EixxmyBVuNpv5joBo1k5dNs",
             "$6$X2B7Zi5.2SldhhOT",
             "$TAiiLopYtLlJfJ0BiVVxBwfsHHCMWKfdyL0a3nsxpvN4To8kPcu9woEl3P6gRlEV"
             "VN/MveIRJkP3g4I6Dmhr6/");
  TEST_CRYPT("h6egLiAd2XnVKiePoST7yDu1B9FgOXzy4N639ll273aMz3R6uxP",
             "$6$X5Jb/AypSFix6bod",
             "$CF1Zuo/FuD/"
             "YUKa7xdJJ.7F4SMXSOl5aRY9YEAP.lcuG1."
             "Q49tqN29I1ea599Dyp9c77jDELs5nkQ0UsjzBiZ/");
  TEST_CRYPT("1dAkzIGW5n5kWnh0HD7X2daMIsNMu9bbhxauAzTbj1RVCN1dGh14",
             "$6$k.eKR9etRaRkTyRu",
             "$MC9r6BKyj7PxupnJVywZqCbDRMUHUlJn90Y0usZRWhF0JRtB7YnIPJQYWd2ry3WT"
             "tZhs9ZcdL9h.A/1lUWsju1");
  TEST_CRYPT("wtgu8B2ypBw8FbogGZiH9dhobMpcIMHPcn1TCzDfJgTVGyqylS0hL",
             "$6$FF5.sURcPLWY0J77",
             "$yTYnOpRmMMJrjvvYZT6.dCiz6BIftAZxVr3MAU4sGThy/"
             "KbS0Gwpaf9p9e8ZGN35bH2UslLZqfJ.Xd8mGAjjS/");
  TEST_CRYPT("92Ljf3i7r0z87qjHVT7k54s5fQCwMtoyYcoh6FHtrBJlMb5thRkVcN",
             "$6$qds6dfiTiwWaPokK",
             "$Yg6.Bxf3v/fBDB8aR2E72ntRpj8byZoXh1f0imp1l/"
             "tIMAmZVazzbjxn8FMWMHgtgJylG97LUDDEqN6if0Yon/");
  TEST_CRYPT("dkqliMrZKfuuvFLNpEmjWyKBas2rCuM0fMHMOwQmzKRzMM7a4P8KXdd",
             "$6$9ZY0mu7hyC.mdGLW",
             "$g9rF02DJvn0HosSyWew.mGT02vqOaVRoeOKN."
             "kUC1tLo07ANQSrWo4O2v2qS5frQE/F4o1M7x5QlysZPD70/8/");
  TEST_CRYPT("wYXBun7gq2IRCmkZedDWBpLAr0LDhikvOAgi33BfFtwgQ6aB15nX9op8",
             "$6$0blMZshOzzBtTScE",
             "$UqnNyvRnhiJhOD5."
             "JZX0EaojgHZYkS1gmvM5EdmZkLo3CPDm6o8SaRrKbgOw6eiVZP0Bvw6Kjd9uuIGEU"
             "1Rm70");
  TEST_CRYPT("yeiO6UBM4sjhGw0nL9I0iLscKotO6K8Z3ehNpIEJsYnguh3vb6R21JmbQ",
             "$6$dwDGqmQcZi19dn7h",
             "$pnft8hEtq4ipshl74v3EDezuFILvMJdRxmNlZVDIcDNeiHYcOAnLrYMA7t0uCTGG"
             "YvpnPUKprm8DP.4bqsjDv/");
  TEST_CRYPT("p9jNNqvqo1PD40FRQ3Ut9fZkzKuiSSL9Ip10PyVtOlDPcXGmqnu64drxZD",
             "$6$huih4OoCetgMQHJX",
             "$b9hhpvaBxkU2k3DgtS.ibAg7QIatx2lvihSPV24DYFyknQLLpLd."
             "0aXHCdzegeM8xlhrx5oEXbeTB/jlgR3rl0");
  TEST_CRYPT("k1v05zoe52mMX1r94FJ0Lfkh1Rj261MsuSGgtk08os8ca52r9PhmBDZC0IL",
             "$6$dS79bajoHjyy6jlr",
             "$ptytz/NVsIrHwegkxl8ma82DVGshb6uVKHNysO4kD/"
             "5JmQagAd7m8c29DK5Q5PIEFQaHk.x.hRzd/V/szaP3Z.");
  TEST_CRYPT("uIIAZSBK03wsJitQkioC80TrdQQyRCejx5drh0yj8q9PiOrnSUe4rUPTrxdS",
             "$6$7buz6rgW.k87qJAb",
             "$Cp9YkmHpS3s.m8B22jmLv1LLUFVTex0sA3d9rBLV0akyoE1kPx2qsMl8xD/.N/"
             "YWTxvLmADoaji9HwJ7e.alP/");
  TEST_CRYPT("xEUkyxYRE03EPxG3ymuD4MGhvTjZSN0suQ7xCc7bgz6pyHPDIoz0w3qKQ2Ve0",
             "$6$OJUs6GL4vuGzM4nc",
             "$QPk/"
             "fVPbHaqlT6mliRz9MD01OYdz8jeBGj9DwNTJ3."
             "KEJthni77sh8Sh5h86gZLCNzPJPCEhvRt9Wn/DCMEPs0");
  TEST_CRYPT("msKCywJHNkC7EO5OgalChfLbYCEe5vhbSM2hQpRqEvaSU5dRo4rW6Mdi6nh9Sp",
             "$6$TYYtXT7nF1XZXxB9",
             "$7.8rVSRvlNLSPBzv/XSWmGuuYB6rfywxg8DfX4/4i/z/"
             "WfyT7zXj8sLBnDURTx7i06Tk9Pnp1Km1/X2CSM0RA1");
  TEST_CRYPT("Lka7evCL2zYIx7FQMlmIUc0kKTlmn2AEk9i0fq048NvFqQtmJKrfn4Ibc1jqsRK",
             "$6$C41LUG50LcszJFSN",
             "$CBjccf.JMnS/"
             "OGz8MAI7J6hZfDTYbKhDkBQyp6TjLWybh."
             "pcVnrvkqxWHua2nHwNjjWMV4PhqSddN.uBvfk.f/");

  // Argon2 ($argon2$, computed as Argon2id), v=16.
  TEST_CRYPT("J",
             "$argon2$v=16$m=64,t=1,p=1$TdYVIKdRpE6",
             "$jXd4pCrgi0ZxbofF+TswbnFbnwv+H+VInThOQh9+3ohDacTfUVBCXJEzMbSU+o"
             "P18ce+tHvQRVW+iPTzrrnW3XFhaD8+WSxg8PhO7b2TBDSj0XA1g+XfYp1ENH8yH"
             "/81lgW6CGp0yT4M9p7nNEHYc7c2O1WrgAFiMputyd0PBkI");
  TEST_CRYPT("1Ln",
             "$argon2$v=16$m=256,t=2,p=1$mVqgy7Nu4",
             "$dgQtgDq5JWWPqUirHOLqEdWUsXA47oeDzKkPhodc56G5wH8ThpgvxTO1wSLDiu"
             "eq6rV5LCCzl9z7Yiv2EXQSYXjxvVf2D//Ud08AieYUrP5j25H+H2HwLEOSu5dU3"
             "5kOZCnLauQjjyGaI33WdaW67rOnSd6TagQQKcOrOL6yll0");
  TEST_CRYPT("BuuRT93L4bCZ",
             "$argon2$v=16$m=512,t=3,p=2$Wn.PTwpyXaWiz",
             "$pyIjN0HyKraeDzCwl9biF5n+zqN4L53uuXcs1uHbdLmhyBarbFSTz1Zj1X//M6"
             "FoB5OwSzb7E52XOT7kiCl5tlFhYST6+zfAtQ70nLk2eh19OB8QfpbqFlEO5Bkna"
             "NOM56NjpwGcMU05QIIDOsoayIBvf4KJxI/iHFFfLleK9oc");
  TEST_CRYPT("3a2O40ilIi6S6dCOUHn1Fhw93ryy7tk",
             "$argon2$v=16$m=1024,t=2,p=4$YqNp8O4fg5b5e",
             "$5/p5jNyLB7v1mBH9bzIPphb6hc9VVOcFuKVElBTaZRDOQThmA0E3qivO5VNtdr"
             "FCKjzyGWUvAEzILZXEjVyYVZHge3HY/JPJaZgRewOIPxSahZK7Z42HxF97ePWo5"
             "IqX5BAtpni2ID4oVvNJbePlWMe0tCO+pWjm+BvGgw/MTrc");
  TEST_CRYPT("QGLnNHf6BqMbvErl8F38UtVqe2kfVv5Im5LPzGFSEifTCcxs8i7iciheCb",
             "$argon2$v=16$m=300,t=1,p=3$3feyvfpQtlK",
             "$SrWJhZhXzwCgSjD+346dII3lFcZ9i23vpQD/bt64j2mvRThLQJf9sXCgpSUcIV"
             "yNXyG3HSyUw39ND/S9y+kfIXsrnV0P1WNT7EZXgbcoJ+V+TF6yGp4K45Hdwq2m+"
             "krtDlOc43s8KO+Ht6vpsHSaiNETAcElGgiMfGUH59vlnTo");
  // Argon2 ($argon2$, computed as Argon2id), v=19.
  TEST_CRYPT("O",
             "$argon2$v=19$m=64,t=1,p=1$EhCkmtxShh/HK",
             "$/vkfgKTMYEC+lxCT6b0TKD4RZw4IxjT5ulnPlHz7iJ3ZhZXUvVFmhznSyBt1MC"
             "B1vYQEsiWpPs88qNiqBN2XTrLheU58yMW2z/gNoz+/JMu3MSlR8kX7MKPMoqIab"
             "zU0IiFdC4DX8qSAm7/YVf4M9gVIpDxaRXtEUQXN+OlVVkU");
  TEST_CRYPT("2Mu",
             "$argon2$v=19$m=256,t=2,p=1$Nqqg9wj05x72QI",
             "$dhFBGZU03sgGRSS6zYeGZLKUs2XwebNwItUC+tHvggyu8h6OTuf3L/gVTWJCIM"
             "BsYl1VQ9olARa/qXNNVYx5KWLSWuBWLODt86KVM5UQyMl4/pHKy9Nz8t8xXHbHU"
             "uflZdPD+PE3jcUuka0//vglDXre89vjSQ6j+sxdXYFip+c");
  TEST_CRYPT("A6HgAWfqrRiH",
             "$argon2$v=19$m=512,t=3,p=2$X17rwevXROPMo6w9",
             "$GdgourNjz3GsIia3oIZazr4dR20UaedNp7EzAvPHLumb9vfZ0wM3m/Pj2q3mlT"
             "9hfPdNplAnVoZiK7wqIuDAT/CMjwiLwgnwR1fA/gISrk8qCyJ+03UxUnt4e103q"
             "1Tf7ZHwgM/zRSC6SkoLuDOAKj5FHw87Dn0vrO0m90VyV+w");
  TEST_CRYPT("fgiM6iT1J8UiWXWt2AyCXzmL3MHK615",
             "$argon2$v=19$m=1024,t=2,p=4$SJbnmfzLVlU5mH",
             "$E5TumfLzt7pAuKMp9o/IVtDMt4NptINdms8TUgSHyS/dnK9HaQs9bjgClLobOk"
             "7CQVFSCQoW8kvkWA2CkVIre2TTp91q13lSKKxastjPjsfV/xulFeTab1dBGN662"
             "0dnVeIDjJFZg87SuADDfLqBhKt/wWLfNKC9nBNIBlN97A8");
  TEST_CRYPT("mEFCDM5UJIWlP4RnnphsYmBQRLwI3VRm6Ji6NlRIrFMOrIjom2YTQ3Aegq",
             "$argon2$v=19$m=300,t=1,p=3$pj055H3zy7iSG/",
             "$JA0HPzGjufJnSagRlnVbQ8mSrKTgOVfBneCoYE1muPREGOIg5j+9mxkqQh6Ntj"
             "qp+fBTtYwTQTt7VNyUbuIPT2qsbz8zhcx+sbMyPy2/XTGGnUKPJZ6pR6yoNjdhA"
             "71TuOCF+15whg7ElaSqX0lGYCX52aSuYG75p+qOPCnVOkM");
  // Argon2i, v=16.
  TEST_CRYPT("I",
             "$argon2i$v=16$m=64,t=1,p=1$WvXq3Pz9WPZCv",
             "$jrh+445jjM1GUnvfd6SgwR872srJwVqm17+8/RHDad2aY0tLcujDvX3YtIgfpG"
             "9FyTmOZQxtWFxh2eBI3oVbOSmYwUzq7vxBakqFNeGcld1CHtgdgHC62sHNoxadg"
             "xmtZVQo5CCcytA5v/uk/P21W6H/CDvG3Y2+pF5ws070JYc");
  TEST_CRYPT("Vs6",
             "$argon2i$v=16$m=256,t=2,p=1$K245bRXQQ.kY",
             "$/EJIv02pmUWqtVT2KJIZUz7JAIJ4aUZudgrJXKsnZNegtsj87MlYelYLTBd3b5"
             "7CK6gMCJ+kOwuaDUyXbjsnLY+b99GLrVIhcC1v4CQ1i++S/dduFw4Ve9EQ1ZeY1"
             "VI3h3cceptb7A4fbN2wfbRrc5ImXaIOuedBB/K+liP4vAk");
  TEST_CRYPT("M1npJUGPrrnD",
             "$argon2i$v=16$m=512,t=3,p=2$XARi6f3h/R.UP8C",
             "$wjT+JP72dskrig7bxbpVLhzwAY/fFYZQyolfrBRT/RtKL8D7kvZxnYUfLf9qZl"
             "ngqMZ4GUcDutBEGWkMD1uietkDohPdmSMIf+tAFEruMDFYMdXgtP3+wlyqZk198"
             "Pp04r9TWV6PnosdYLOK7M+aMkyeC1o1YTRsrhmc7Czn+Vo");
  TEST_CRYPT("XwAaPIWzQP1Z52GmhXLwYc7FtCi1ENk",
             "$argon2i$v=16$m=1024,t=2,p=4$5NyqNlQfwFdnjgHJ",
             "$QpdMXqDSahLUgbGw85tF20+F4wmB3J80HzJGwyiZy3mhzDRSxVpZw1tgN0L5m+"
             "LS3niBI6WAGT2zwrOQmk94SXYR6vml6pXEyhiHX6ACNaV6+ImCac+lSo2aJAopk"
             "CnFThvvIR9h3WRPiJBvVkVla/NxuneSEug1TCSBM5ZBIdM");
  TEST_CRYPT("5A2RPLcaZvoXBZ6IKyB4cCn4OhIPE8aZxS07G3A1ePjY2hYfqfJuwIY77H",
             "$argon2i$v=16$m=300,t=1,p=3$kg7M85vkQf6",
             "$HUZAcvx2OnU9UrpXnen+FtVPb9N4KlGqfy788INP9sQ+VGw8+8lGRIZnkG0k6n"
             "7PjgjyeS8sFFvy9huhxGOpoNF19/kOeP5I4eAqIRDC2MxcZnoCgmXcbjsbVXRFq"
             "ZGkraqa9lXy24igYzLa8ApDCrWNvPjPtx2ZHQw1Mqz3suE");
  // Argon2i, v=19.
  TEST_CRYPT("p",
             "$argon2i$v=19$m=64,t=1,p=1$B9rW9nsP6LPboPNB",
             "$Ob9KOpOIuUB2be3zW5RlwJF0f6Ly+vKqMyr32cSz1kolSbBstvDg08tDsmBUbd"
             "c/CndaBBMx9RbHoMA/k9eyZuelETtWjRx4yBdrdGRBWauYk2CaIL4bFjwOlfUW/"
             "KmGbkJWoLk5m2EdvELnL5uF+RkJPOIIQS/B5IzkfBp+wV4");
  TEST_CRYPT("LVp",
             "$argon2i$v=19$m=256,t=2,p=1$5kVw3./Q.uxx84fi",
             "$Q5CNUV+scnvofDGqfOZPAb5BygT51km/WeT6iXEkoCyL3n9921ayMVVdpqNYws"
             "aBQk3fzVlHo/i4UewT+Fb1FYxsoeXr1OEU2Hwx2z8t5GFxGe1qEkswcH8Byso7G"
             "cWjeE3XgSAWzd7zeq2qu09/wG/Ln8luqCEunW+CUiln7iI");
  TEST_CRYPT("4naWgAapyuaT",
             "$argon2i$v=19$m=512,t=3,p=2$K4jYOqDeJ",
             "$e9nc5gatS0DTduHFtS9zHw6AkVWn62tmxOh8zCV8AMcfXioYbiKyWZ9pNhGHCO"
             "81cJa4sSA92ETdbr9Alr53tRqV40xxmJPLVXDzONo2YA9uR9O74v2DQOmzO3CmM"
             "yntppc7eXinG2cGGVIoDJTpbpEfJVEjIYUhZKigg40Bpj8");
  TEST_CRYPT("jWrq5eZZjN9qZcumoggPkopeX9t6X9y",
             "$argon2i$v=19$m=1024,t=2,p=4$XJcNZVZ/D8Ho3M",
             "$u8Ea8IRVgFGNeB25qMHYjV4V5DZLDRM+d8gCHABovYWyhnB8ZozE+VZEmfIk5z"
             "LHyzYO7pyXCMOFilWgKSH4vwaviXSUyFBe0f58dn/rkmCOq6MHR6nWP0lleZjvZ"
             "6BMpTY1yJPlXADFligjSCIac5DVP2rO60yYicAPCJ4und0");
  TEST_CRYPT("zKV8P0Aow9MKoHZhRyG5ct0oo4yeOuiwUG9cyX4tBLjCYlahAy6KQziVMK",
             "$argon2i$v=19$m=300,t=1,p=3$2gHLsHHMEz",
             "$DK2j6cq3/OP75yoNmZ9esS6oVBkdKRVspvyuz/xEHISZ44mytf11kt1oFDVqZD"
             "ap4qbtGJGIZeeAW2Qtgu0SxPmejYzA/rDbmJiQigg2RH62X0QFIGuWea/rYNIB7"
             "D1OpzxbBWOWypOjwY5D1h7/YgrsRAC9mTnPm66PelGAj9o");
  // Argon2d, v=16.
  TEST_CRYPT("q",
             "$argon2d$v=16$m=64,t=1,p=1$/r2GmWnrXOVc1",
             "$b/Ha/V0/CRgld/zLrUS17CyUCqD9pmecdlqgWBDJ/1VO4V0+6cAGZ6FbqWeJrq"
             "RolW0L1yCMh9A9++XwkdnQJXarNEMF0mpEjiXq/5EEkWqXxbNeiqcKbJwS/Xy8H"
             "5M0V/x6WORPZ3ikga2faeKkiRdC9k8lOjGSgbW9xeSW17A");
  TEST_CRYPT("zcy",
             "$argon2d$v=16$m=256,t=2,p=1$QRJZ16a8Exxj",
             "$nRetdxknrDJl2gOXSti39jVKhwukU/i9+Z7k90I9RFvf9sPqumpZ6TZ2Ol8Xxx"
             "YW/dQBl8WOL7P3WcbARw9bxNrb8GIrBusDEfamRyKvXDhBsld5XSsD0aBiKTlLf"
             "79wFEizM0z0PWTPxTc2Iz4JPc7DmI9URg1tsiiEjgSqwj8");
  TEST_CRYPT("kDcjJ2C9EnSe",
             "$argon2d$v=16$m=512,t=3,p=2$a7ORFO1Hxl",
             "$x3+Ieu6AlAmZceTM0jHQnK10N8AXH+rnhzbJd5JUkme5gBYyCBikVNFqI0e7Pp"
             "vwsCNfzho6JiMOpc3NVpH+cbyYzg+4bqBCH5I/7Pybe2j+h2d4H3zVsJZCMAn0J"
             "dKSENjM7Ivh74NF1ky0ac+hIbuexuAEoQtRdeVDBvUgPVs");
  TEST_CRYPT("zGmI2CbjMCp9KOCywl3YVGCpZLF718B",
             "$argon2d$v=16$m=1024,t=2,p=4$WRG/wqRS",
             "$l9N2g4ZEoWGEjCXnXYu8mcdsvKtyl/ic9ltDXRsPAlQGRaEgV9h+Rrkf4ufN2N"
             "FCbpe0zgFgqSkE6EkDZB2YS992FEcJPVNscbZvU+fMu9Q0bwyWPtBOrlsEmLP33"
             "YigpeVWGMLc0c5t4GdtYuaXFggJ9LzFEHumkVychaWjxbM");
  TEST_CRYPT("NypiXZWuP2M2EA3aeqZh8m2pOSSjJLtMXTHhExPd1OywCHMT98TbQSvI3c",
             "$argon2d$v=16$m=300,t=1,p=3$WbCDQT61c4qTTzq",
             "$z/BGAdiHwI3gUB1LSor7kVLaPGkPK2kcYtC4qbwOxHN+Ij2HepkWl2SNHViO6h"
             "Vig7NZ326jinaV8yNzB4Z8PiFLD5wXFAO4AwvBmqXBCEWN11fxOxh+gteDt06XZ"
             "6BN1M9WrJk3NYkwfUlroTRvolj/z0wqWmKwZRgEDmOTtw4");
  // Argon2d, v=19.
  TEST_CRYPT("h",
             "$argon2d$v=19$m=64,t=1,p=1$DkkFr9beO8iJF.l",
             "$mPUQx1fpCw0gl6LnwnHg9kLnSqjtGsH05hPfZlLmy+zcBK7LiYUnAteRoB6l8S"
             "DJy4hZ2kXtzvZ6/42fz8HkhJn+7jj7CNuqFocLfaU3x69OxPhHrxCjpzZqkNW21"
             "gn7zTTLt5LZRTqZJyBKXfl4+3F4ah1S3z+HWRJ6hcPotEc");
  TEST_CRYPT("fSm",
             "$argon2d$v=19$m=256,t=2,p=1$sx6IF6eLaCPKg",
             "$RXZVmewawOvyjaxJ8ydKkfbnlwh7w9xr22v8RXy8Un7NY6bin9W5ZHPVL+gy9a"
             "dHzVHWo4uitF6NNxTd9sxNDUTvbWZnUulv42cvoqDcp4t6SDwdfy3q2L72Eg3r+"
             "ieR4VzuKojFFC/QNDFuI7GVdoSvHztLdejBtKps9dlABH0");
  TEST_CRYPT("YkKnfiY2EOGi",
             "$argon2d$v=19$m=512,t=3,p=2$VPyTA8jNTzFW",
             "$09EkPQddyIB5YGWXvhy/sqZQXRq8HiP+k4H2y1lZqA8k4377m0F287AnvXmoGs"
             "k0gU7leAlmel8s2ddwq9z+y+94BwV6OQn73pleS3LA/nMEJ4PXUad9JsKQbfhrD"
             "MczfbSVBmoPwAkGTJl1SRtiAE27Ym0Cel3I+KrcMSoMG1A");
  TEST_CRYPT("uLKJPCzSnLoTNcDB1QoL2colbP1Orv2",
             "$argon2d$v=19$m=1024,t=2,p=4$mEeydjJgHOHbP",
             "$roCVeqjsdcKEkTBTVEx1OXWiOTt5HLHGmGKzXB5cKVgWV57Zzgud08fWpTil/2"
             "QY82hh84qY1H2msrBHwfBuncl3Z/n9oZXmTVFCChOKjOd12KdbH8rF1/9a4pnqR"
             "+JSDj9UiiJ93KnNcoVi7j8a6NFksW+9XPeSJ42thdU9M0A");
  TEST_CRYPT("6LZ1PKjgCw3alruN542YSzYszEUfIexPvDe58ZhyPRm8NKscv3ZWGiJ85z",
             "$argon2d$v=19$m=300,t=1,p=3$ad1tJfbpqbOU",
             "$h+pdk0IKDnuqAHMUFUf0qBIAVa5kPL0/tUqrosADwzLpzXUnm8jA+IonJfD/9v"
             "ULg/uF6AR459zTg21fQzkbfSy9H+Cxmrs1k4lSLmO4LO+IAaHzwBr7SeXO6ER4g"
             "Az3CEOybjOTbqSUMHWbRvkZlzdFNWcrYdHTdvLdD1T/mGw");
  // Argon2id, v=16.
  TEST_CRYPT("M",
             "$argon2id$v=16$m=64,t=1,p=1$u.s7pwd/Hz",
             "$8w4n4YvPIIBSADx6LzB5YK/Vk1b+tlfTma120/O3dg4kJQqvqtS0uRZCTagM5r"
             "xdBLkRFLbv5qUbdmUz4ZO0QxWVY7hlNRVaD+Ies8NsHWZ9OqgrW0NcRv541gtNH"
             "uB1ScbEX+9p4PUexLJhgcL+A4DmBXCAJdlEa+Ihcz6c5PM");
  TEST_CRYPT("z8t",
             "$argon2id$v=16$m=256,t=2,p=1$glzbL3cucy",
             "$eOxCrJXxjvsYkrQCUndsLtYN5TYVIa87/3a9cjWp88UP0NL1cdvB0bJYl1VXff"
             "IYPQFyrF6hCtBhqGvlpeH8ybW5CvMtJXIKvHUlhbhQO1yt/aMOV7UkOP3FMeBq4"
             "Aa3owTZ8+TFYQlPclbCXKVxXZLmyBtsxXpsffGC7xPXQoA");
  TEST_CRYPT("GPYGbcXUwUD5",
             "$argon2id$v=16$m=512,t=3,p=2$FKDE1bQhazgIG",
             "$guoY4uMNVVz05Um3Qs9iJmecr+sT8fHeIyJOKxqa7ubvbJVmrr+CpV+5CAQTxO"
             "nVfsn+KSRgjgI/RzT6L9OTiW2aKTMJM2LKRh8YfZfcRHxa8hcCGqRe5RXKf+Jej"
             "8Bs33RVQwyQGp3rar3sK4aZ4cwyBcINY5PUQLBIn6L6zuo");
  TEST_CRYPT("lM8273cWmSrAPCWy5vYbn8D6m5Ol6f0",
             "$argon2id$v=16$m=1024,t=2,p=4$Gr2K/DHlhe",
             "$P4QYBl34j7qHl1t20F6yrByxSsgfEcN9Ze7wbpsfwTYtay5XQPF2qAjEPu7lXb"
             "sNLHgc+612oZ7czJh3qxUA+u8ISX39+60xuvUnOgOSx/x1+u8aSiA73NmdfUO+n"
             "1DB8Luky7aGQxPEzbf6+2KCInRxRkkV5keFt/TVRYrpsBE");
  TEST_CRYPT("8YjVCv8F41NZh6JUHfA81gz8tzS0pbFA8HTvCkXzr0XsbNqegLfnVrfiam",
             "$argon2id$v=16$m=300,t=1,p=3$mua9WRNfz",
             "$X0HFcbG6DeTIhb+vFiW+q2WjoEcK7J+d9uGmVmiUqAyhP04a010Ws5JPOpEsnZ"
             "08rW+508ez1SmT+opPwtRAlfDay0QSguACQQwPaB/FhgfmE7KWLpjkfkD3/SI/H"
             "7Bog78Xo68W9aazBrBcuPFqFLZRvDsurUxH2pABrO8j9k4");
  // Argon2id, v=19.
  TEST_CRYPT("F",
             "$argon2id$v=19$m=64,t=1,p=1$lqUezPpqH1sIG",
             "$s1M2HdOUGIAEBn1qjyhq19HcUlpql/nkXO2HWHOiqipxg6xoi1WxyR/5DmoE+I"
             "PMnsXG5fRJNWa3sGIWx/FLvO2twcIjD1cgCUhuL9C/ZvA/8+S+xxyBq8WQBPN1i"
             "2DXstKYfjBXAa2K5TzD2mGttdmxjHflRDYS++LHhTs7J4I");
  TEST_CRYPT("KoM",
             "$argon2id$v=19$m=256,t=2,p=1$roNPHCWV",
             "$FXtMxeigdZfZaN9DHIGMQU3yQx1dke0svB6AYEa+8s3cq8QlH4qjIgbACR06OO"
             "bBPCZ4c7YUMYT9X3IxANPSiwLXOArNkZ1NRkLx8U8h3ZnMTwDNOMDUnhCDIfVsC"
             "TRKw3U4zo94FrZoq//4kj6woV6qhy5+uU3mtQS2i80rO8k");
  TEST_CRYPT("jVP5qIHiwiYw",
             "$argon2id$v=19$m=512,t=3,p=2$18EpyQ6aQ.BE",
             "$QMucbLE7Ekr4W5SAX8CbdQtnK35jvpTguRHdkiVnkFx9MaSSwlC7NeDYxiIeKi"
             "SXqKuaj4mfLVPu4BUgmJbXxIT19gkGjGHJdl5poxLuxaxHPgd+3qLnOpC4Oigg5"
             "BjIGLwd4CF57PzllscTT6AN2rAZSSCpuiouPAaUVfBCjPY");
  TEST_CRYPT("p5Ikl27nQhtkhPFFpMdPFbjY14ebqAx",
             "$argon2id$v=19$m=1024,t=2,p=4$4IxUJhbPjMnNo",
             "$Xw8wK65w2mZHtAkW1iUWeTdXTAaNuBK6uHcWRvRzny83L1yA/sKmetHALb6KII"
             "X3BuRw48C2WjcEhrTgzMSuZ5zF4fsX1GJaHEJ+fOWh1dN8YVwGs1IUvR+AAArbj"
             "QrV/EKTJamL2EAPi1jKDz/FK60xUs5ym6Y3yQ6azSzBYvY");
  TEST_CRYPT("vSHCpZmxvA78ZUEkgURutWtnAM4MkGHXmqERIrKQdBup4813G7BWnSiSpB",
             "$argon2id$v=19$m=300,t=1,p=3$I5RyekKy",
             "$Fas38qBsflOVm00ipbDIHkPDi8gk3BBMBaBWyoy4/jAphS/Tu9RAFZDFqjOHNS"
             "zLUnEfWoMhcOv4qUaCE1hPnu+IscUJ/M1/5euffn88B3S002ZeMFofKKHtLWNLA"
             "2zrb/kRkasD2vQA/kGYuVn4cF0+qQ5sfN6JuvWeieQGKG4");

  // PBKDF2-HMAC-SHA-256.
  TEST_CRYPT("",
             "$pbkdf2-sha256$i=1000$Y4NX2aLY",
             "$v7Wawk69F7wZl25oGopmkqCTIwdi4KWPPL6L1JxMv+4");
  TEST_CRYPT("j",
             "$pbkdf2-sha256$i=1001$1r.cLJ.FBwDYk9",
             "$avSliEfI/1N5/iiNRU1Ijd2tWG+322v6evJhU1UkVcs");
  TEST_CRYPT("DbmTLVqrI",
             "$pbkdf2-sha256$i=4096$sCfdU25vgIQCQ.6I",
             "$lXDTGSaCqMK6mqgJf8XRWqtOVgHIUzv5hfd31fKLmAk");
  TEST_CRYPT("iEsHmfj2OO5T7T85DnXr",
             "$pbkdf2-sha256$i=10000$IEsF8nXcgG",
             "$oZF+ewCz5eso2aINUMScV/pUJFAki3IV33drUvg1D+A");
  TEST_CRYPT("929LbHBbFmiAKLhi28pltQ7oYPUsj7NgwVBQxQYpNy7R50CWI18ucjOBnml3kZ3"
             "K",
             "$pbkdf2-sha256$i=12345$vnlvj4WYK",
             "$DqpYrTFdoWKgPUjgQjH8OTfGu3kyVzJFdyLUCVRgH+s");
  TEST_CRYPT("bYJSkvkZjAZndYHgXTiyI4jc543HZ6q1U01G6QDnfdWMkTzjtmHXzzpQwCZ1hJP"
             "Yf",
             "$pbkdf2-sha256$i=25000$snt3oGEhs3",
             "$M6rMDUUN4kpNgWKIXV1hb7Q64nMGmeEC3NJxGaf4Ppg");
  TEST_CRYPT("FW3Dsa81lj6j7sbagIsFQk4BbRbPG9oqarCiRteqOjiCjrfyLFQImF0oef03e5w"
             "KmdCeRflfiJdvnkh17VO69Ah2LZ8apJgNrX2Z",
             "$pbkdf2-sha256$i=1000$TGqr39B2",
             "$6RUqUH+HASF2v64UmaQUySXQ8DJg1C3+ONwO/+YGLh4");
  TEST_CRYPT("GNjNtZuJQnZMULa8rNS37MBqYHlIPjqS7yskrjGuqp4nYbz9PJ0XofzAAaCc5fz"
             "dyNvXSak7X2xCPJhuR9ohWG7Vp0HfOZttNW4xlVnO2A17LvSPSPVz2DNcL9VCg3"
             "Bq",
             "$pbkdf2-sha256$i=1001$f/jf76CnCSQ",
             "$aMGCesojCHNHjSCreZyNp0g8MnuibND1syiN69aJKDk");
  TEST_CRYPT("6OH6iRFDwXMYqGf8r6syB5rUhZouV5ZmFP5shwLJ6TGizUsdouJvZ594cJfRAwu"
             "iQQJ6GGCsaqYQrFKdew8KcIvid2sU9CqAhe3FVq1gMHNQZzdfLmNYBMo7xItN6Y"
             "2EW",
             "$pbkdf2-sha256$i=4096$eArRPtNoFf",
             "$4c/Gu3wC82rYpfCA4s32YJ54uNkhOCGpquVi3aVhwzQ");
  TEST_CRYPT("9hXhMMZgT5xBExepmisGFzilQvvGv7TbtqdgFJj1G84qmaibpXIBTeTGRsWwqYP"
             "PheJCSqFQynh4ghVJ7zdjxO1KRjIHE1tiaf56idUKobKduNTNdNRgAGHctYVrYZ"
             "nx7IWYMxJWsIXG8CLHx8kd5HsoBdsH9GHRixOvkPPbfnp7iRV1fWtfgF3lgHYCc"
             "4boJ2nHIysN",
             "$pbkdf2-sha256$i=10000$6to3RoqdOPFHz",
             "$Mno7FSIU2FZSeun+c08lgaChwx6SSyMeiDzMLpC7YkU");

  // PBKDF2-HMAC-SHA-512.
  TEST_CRYPT("",
             "$pbkdf2-sha512$i=1000$hf0/efT8P.Bd",
             "$UOkqVSe+N58igEVY2cF+jQ2iUXkCyA43IKvPINjViiPzk855lt0SwUH4Ji1tJw"
             "4fpPCpKWgefWzuCnJH7sEHhw");
  TEST_CRYPT("d",
             "$pbkdf2-sha512$i=1001$9bpKdJ3Zh",
             "$9YtWbi85zqbTyRRPyDE+pX0Zqc4z2uosJy8cOFoDTckY1sVziGJOxseD/hqgb/"
             "Bx749l8qnFt7Lcz15o7r3KXg");
  TEST_CRYPT("BjHq6azNz",
             "$pbkdf2-sha512$i=4096$55yJNHdXs3AqhB",
             "$IGn64Ppt0GJ68XVOzn///RXTwgYCH8iCSB159z+qAeLT8WHFlTbPccAX8BF8tf"
             "FeNpztA8fOuNiYPY0kezKerQ");
  TEST_CRYPT("npUgMjDdQOE3bhn9OZ4s",
             "$pbkdf2-sha512$i=10000$PK6ImSuwkr5j8tiL",
             "$QMcxjAxzOMuXMbEWcb+xMBzkG+NZBNtFZS3CnMghQVVwNoBttKM5sArv2rMjcm"
             "OCPPj/ZUTntHUfeHE/jRG/UA");
  TEST_CRYPT("HxrBdnv2WUfwMzbJMRjJu9ffbsT7m8k8lGPwL5Q4wsWRsSEjYbEpTPAMIbbCmD1"
             "g",
             "$pbkdf2-sha512$i=12345$Qy/gp0zX5",
             "$2EzdvXR7hUKJnKCaQXcwnNwVruWzTyVfFFv03JrtWDN+n161y3gMFgxq/l67gw"
             "Vy8Fdn4lGUkyixMVWQdl9Prw");
  TEST_CRYPT("NykGGZEdCRlNYl7LL9UNjjk5b81lsEocuw4godVw64nP2aKTuvTdIbun8GcGpWi"
             "z9",
             "$pbkdf2-sha512$i=25000$6398jgSxqfAXmmw",
             "$OxIjHT7vlPbt5AaHtwhilDB1umJfAryzJeYZvV50bKarR5dfkZo1u2iK0p69JY"
             "K9NkMFBNBrY6z0sH9Z+jk/LQ");
  TEST_CRYPT("vABSoRPTTOp7uAueQPkQByM5UyTNjPzhYhbqjH2sTTPoue2I3dye0TUzjdPNyRg"
             "FtXkhIJ3icLGEzOEvLD111d5uv2evcEqDs6BE",
             "$pbkdf2-sha512$i=1000$14K5XOcSZkJVK3r",
             "$7uE2RLONvJN3VOw4xSsnE84a9yVGlfK7r8L88z0PS0en066uIBg/olRYtQ5agy"
             "wzNe68hPUj2NeiaR95IWMoyw");
  TEST_CRYPT("ZAkBgCY7cnC6BgDvawnk3tfavYuotpNJhIqj6fDN9yeqzkDxBme0r1irZEUBovg"
             "CdWcx2pU50fnGkr8dLjIl2w4V8gZsDDPanYZDXcFV6Jedi9eKdsvWj2B1BXPkoV"
             "Tb",
             "$pbkdf2-sha512$i=1001$dXp8QWN2OL0Y",
             "$6c+6SqrTrB4PixzCrJ0nxyhXXQV9ydlg2NgKDfxFWbjrQIeUeEsDOuPANb8hQj"
             "lan/rOqKGeT7RsZcLrIgNWKQ");
  TEST_CRYPT("t0LfiGaNTE9Zk8f2e6ZlYVppDoRWq0JzpCGGqHPaGh4aN7YVTx3fI7uZs3eB5GM"
             "SFNuDF0rNQLwI44MRJvEKJqhBbfZ8Tz90W9reyIFKY79ZI9VCIyxk0RGSS1L5oY"
             "Gjv",
             "$pbkdf2-sha512$i=4096$Cfel1xaY5FOX",
             "$JhvhtOCmotHbDgnv5JsxMTC0FTRV8qFZRmtUHJ0QN99tLtjWr9C1+ZhX7wgp+k"
             "c3VofXhudXSDwRS2wOrxWv0Q");
  TEST_CRYPT("wpLVSAPNmx6rLyJaYQLvPaOrPxRpJO1okDognkKNR61McpIn81H8vuHuWMvxmkZ"
             "OjhvpTssmn6IOzkvl0nTfLuLVHQkdksZOrkPgxPwiSW0WX8XHbvmMMZN8fv5iRJ"
             "fEUX9NrOFMPWUNlFs2FyWTY08tlIQJ3HTSgyqM3XtbEeeCa3ZNmAyuaT3guuA4K"
             "HgMBhy5ijL9",
             "$pbkdf2-sha512$i=10000$ljgxXq3jq7rAI/uj",
             "$MolSraZGeQx6O1sbJNN4kcQ8kS7BVMgdRMBaZnEEZfVaioJQ9MWojZF83N6/vM"
             "8cJKgfmQEL9hJvEGA+PpilPA");

  // yescrypt
  TEST_CRYPT("",
             "$y$j9T$ektH0c9sVQSUwg6D0oISC0",
             "$w.DVwd8dyy/P5LCiwIHYerVXTxW4azl1qMDk99.EH64");
  TEST_CRYPT("a",
             "$y$j9T$7cRJbOm7HwM2jKpHemuLz/",
             "$2SbPFTj9BShvZxiKr.blY0RGaI.YZ1jc2jJzS6f0XiC");
  TEST_CRYPT("irpk2IYe",
             "$y$j9T$t2Lf6eIPQ64",
             "$hXCSK0J5NlPMugjy4fgSqb872Jtr4v4qT69GoJ36IV6");
  TEST_CRYPT("tRRbWYmzdRxQdJRd",
             "$y$j9T$gYpA5ZASt3zAhF3CmHF4P1",
             "$MHtk3.FINtw8Zu7lGEmeU1uKD.LKO/lQkGlKhbh0vv3");
  TEST_CRYPT("OqZVFzI4bocLh53MaUEYn14aqZgEHkS5QJNvEaCecKBGOeyUaLbRT5Zg4NAkzRn"
             "ou",
             "$y$j9T$71ENmQbHiw8M78vs8jf5QoR298J87qc2sqitUCLYBz1",
             "$Nz.wabPAG1SOV74BwEe0DbPGFQUHMrwG//WNUs0U3Z.");
  TEST_CRYPT("uZWtt2VnjbOpc4A7wK7CrVGMLn9aj1BxGjhKc3ZNTQFFnDM4mz32H8Ve6VzhHWP"
             "sneVA12gCaoefaTzVgg02i2tCw5XMPKr4nRLz",
             "$y$j9T$Od.Ztvtp2NUGWGqNYSvOH.",
             "$/p39iurAf6DcYXsaTdLjKGvyfnTAI9iJlc03MN92KL6");
  TEST_CRYPT("NRc",
             "$y$j15$A8upr.yg7NRitEpLspFat.",
             "$/5JUYt31OH.0aVYePcKbdoCdlLJRjdF5sYOLDJsRdv7");
  TEST_CRYPT("Xoj7dMzC5epU",
             "$y$j35$Rr844Vf/xWghR7.LERBxP.",
             "$.KV2JW1hhc8hRa8dtfW1l/L.YJhvziWuRopxbF7K5y8");
  TEST_CRYPT("QhePtM7kQZCRIwpNg4h1Gu92hE9SH1BZe",
             "$y$j55$puq5ZLcD2l1",
             "$wl3vjk3BOzt3rNJZYynmEC70qVsup39sVxEt3ufKgdD");
  TEST_CRYPT("t2c4uADtkgxoR7nFY6MJ",
             "$y$j4D$aIcijAnc8F/fNwKxddU/6.",
             "$Cv0BtdiqZkPjq89h/ovn1PI/H7rFvqoDqzJcvdPiE19");
  TEST_CRYPT("uEKqyMq",
             "$y$j7D/.$ekKQ41/X42POm9Qk4q.cI/",
             "$aaNVyE185ex0GNzOuYEnyGX6363uaIKq9CIbgi8LFqB");
  TEST_CRYPT("exRvQPtymHgtADWb52r2CYRQZ",
             "$y$j85//$.eRQ92AR.RlCAKMROaj0l1",
             "$a8gwB5V2IQ36qVqD2EIM7m047sBFNAz906FMrot4aF4");
  TEST_CRYPT("FRxxZUW1efSZghCbNiNSi3IHtBFrkXDKHT7SV2sY",
             "$y$j6T/0$d4DVhrNoYj1",
             "$BqrJdmjRrqRrBI7vFlScGZL3IvWWydEGltMMrzkwju7");
  TEST_CRYPT("h0pKClndm",
             "$y$jAD$zEUgRTIWSag.R234Dyuuc/",
             "$y0aRT1ZeASdqktrnQEniejUgn2ggaGSgDCU6qDr2B.4");
  TEST_CRYPT("KlHWNzPDQLPmN6oO8fhZDmOl7Ylz1O",
             "$y$j9S$ruhKqW7ZnCh2wJx/xTFle/",
             "$iwRx21S6ltHj19GFtlyvPfSiyWY1c1kGLHS3XmftgdA");
  TEST_CRYPT("rTui0",
             "$y$jB5$lnH61iSNQN3",
             "$LvOmoO1RFLt9ZysoO/ALvyFXTVOfyJkQ2pGr2GAkp3D");
  TEST_CRYPT("mkdeoRmZzD5qwovQfQ0PwuSwM3Ptdy9lldHtntaW8fN3jQpXWdaeBnM7ZYO4725"
             "A",
             "$y$j8kD$S6cPbfCTnRHn80aTFYTtZ0",
             "$t7clu51hdMMJjQ./c3JVeE/u2jJz5ByBEzfnwvFplV9");
  TEST_CRYPT("pE2j",
             "$y$j75..$X13IXWHtvIq7BWgTRUG0i.",
             "$Gj3cUe3lTqVnbYRS/TZFND8QeC6s7w3S1xJV2WM9aI5");
  TEST_CRYPT("Dq1v9YJ7IuouH1npdS",
             "$y$j85.0$tgSB1MaLUO8MpRA1ughuk/",
             "$DxEQXxA5Gv.0ewfT6QT9KPj8IATQuTmIOKo95Il9aK9");
  TEST_CRYPT("bc1axjPvlFmDqSxYBi43iPLUTqRM0m2gWy5M31gTBbnE9BUAJg",
             "$y$j7D0/.$DuNwXr51/w3",
             "$gFOjB4GBIdtNoMoyIYWimPy/2KNVbvmwmzm6zAhaBm6");
  TEST_CRYPT("5xQ0pSKWbh",
             "$y$/75$lPYRIfVB2CZiA0OWzbwt.0",
             "$RDoxQs6O8zEfn6uPa9pTzgfpdfD0RDOFGYe3uYg1Gt1");
  TEST_CRYPT("openwall",
             "$y$j9T$AAt9R641xPvCI9nXw1HHW/",
             "$cuQRBMN3N/f8IcmVN.4YrZ1bHMOiLOoz9/XQMKV/v0A");
  TEST_CRYPT("pleaseletmein",
             "$y$j9T$e8R9q85ZuzUkArEUurdtS.",
             "$esON.7y6H.u3UCPVCpbRFueRpAut2n2cMf1EhpjbuiC");

  // Custom number of rounds.
  TEST_CRYPT("Hello",
             "$6$rounds=1234$World",
             "$jdCCRAsVFZxDmpUraC6x6nJypNALDJAc34JmFuPgAZhmhcukx8LGLuDuVbU5WIEz"
             "j/HS/w4OM0nAeo5lttBAX1");

#undef TEST_CRYPT
}

TEST(crypt, hello)
{
  const char* pw1 = "123456789";
  const char* salt1 = "$6$wow";
  const char* salt2 = "$argon2id$v=19$t=2,m=19456,p=1$wowwawiamcute";

  ASSERT_STREQ("$6$wow$7s6Rna6C4nc8TfrcT.YVlxKl8aqmO1fef/"
               "qg0wrc0dfbT6L2DCoHhX8VaPYLUfzE/ZGwhiatIHb8A6/UzS4PJ/",
               rs_crypt(pw1, salt1));
  ASSERT_STREQ(
    "$argon2id$v=19$t=2,m=19456,p=1$wowwawiamcute$PN/kMwGeTkLzKk/"
    "7Ogx963Ug7M8n5TjHfW16FUJz23ygwVDkdHQMgW4PY13rKyGzY+"
    "0PjCPwj3UzV37u3oAeqKS5q6T3I8or4stu9KS+Ptu/"
    "zetLaUWzlQzAI03SFKTRkLs+xppH9pmOE8LGEV+xrPrdww77O8ydzvMjcw81fNQ",
    rs_crypt(pw1, salt2));
}
