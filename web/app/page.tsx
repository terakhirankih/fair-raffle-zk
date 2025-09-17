export default function Page() {
  return (
    <main style={padding: 24}>
      <h1>Fair Raffle</h1>
      <p>Minimal UI. Upload peserta, generate winners, submit proof</p>
      <ol>
        <li>Upload/isi parameter</li>
        <li>Jalankan prover host</li>
        <li>Kirim transaksi verifikasi di Sui</li>
      </ol>
    </main>
  );
}
