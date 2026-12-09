# ErrorMessageBox and InviteMessageBox source audit

Pinned upstream: `electronicarts/CnC_Remastered_Collection@f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## ErrorMessageBox.cs — Body reviewed

- Source blob: `8c246b0626139dd5a4f60765609438f4ec661b3c`; 56 lines.
- Namespace/type: `MobiusEditor.Dialogs.ErrorMessageBox : Form`, partial class.
- Public write-only `Message: string` assigns `lblMessage.Text`; no transformation, validation or null guard.
- Public write-only `Errors: IEnumerable<string>` assigns `string.Join(Environment.NewLine, value)` to `txtErrors.Text`. Enumeration is consumed by Join; source does not catch enumeration/null failures.
- Constructor calls `InitializeComponent()`.
- Private `btnCopy_Click(object sender, EventArgs e)` synchronously calls `Clipboard.SetText(txtErrors.Text)`; no catch/fallback. Clipboard access is a UI-thread/platform side effect.
- Imports include several unused namespaces; no additional behavior is implied by them.

## ErrorMessageBox.Designer.cs — Header reviewed

- Source blob: `8c07eaadf32021c3a04b0ac75169a41721429b1e`; 158 lines.
- Control tree: one-column TableLayoutPanel with message Label, read-only multiline TextBox and FlowLayoutPanel. TextBox uses both scrollbars and disables word wrapping. Button flow is RightToLeft, with OK and Copy.
- OK has DialogResult.Cancel and is assigned to both AcceptButton and CancelButton. Copy Click wires to `btnCopy_Click`.
- FixedDialog, 447×285 client area, no maximize/minimize, hidden size grip, centered on screen, ShowInTaskbar=false; caption “Error Report”.
- Dispose(bool) disposes the component container when disposing=true, then calls base.Dispose.

## InviteMessageBox.cs — Body reviewed

- Source blob: `a59ed72fb418c6a450f107bc035d4b5a5d45d747`; 39 lines.
- Namespace/type: `MobiusEditor.Dialogs.InviteMessageBox : Form`, partial class.
- Read-only `DontShowAgain` returns `checkBoxDontShowThisAgain.Checked`; it does not persist the value.
- Constructor calls InitializeComponent.
- Load handler creates a new Icon from SystemIcons.Information at the PictureBox's current dimensions, assigns `ToBitmap()` to PictureBox.Image, and disposes the temporary Icon with a using scope. The Bitmap is not explicitly disposed in the handler.
- No other methods, state, I/O or error handling occur.

## InviteMessageBox.Designer.cs — Header reviewed

- Source blob: `b6c6f851df23ec4466e8defefdb294cc7421a121`; 153 lines.
- Control tree: top-down outer FlowLayoutPanel; nested horizontal FlowLayoutPanel with PictureBox (32×32) and explanatory Label; OK Button; “Don't show this again” CheckBox. The checkbox is not initialized checked.
- Text: “To join a game session or accept game invites, please first exit the Map Editor.”
- OK uses DialogResult.OK and is both AcceptButton and CancelButton. Form Load wires to InviteMessageBox_Load.
- FixedDialog, 425×97 client area, centered, not in taskbar, no maximize/minimize, hidden size grip. Designer's form Name is CheckMessageBox, while partial type is InviteMessageBox.
- Dispose(bool) disposes the component container when disposing=true, then calls base.Dispose.

## ResX resources

Both `ErrorMessageBox.resx` and `InviteMessageBox.resx` have the same blob SHA `1af7de150c99c12dd67a509fe57c10d63e4eeb04`. XML inspection excluding comments yields four resheaders (resmimetype, version, reader, writer), zero data entries, zero metadata entries and zero assembly entries. Schema examples in the XML comment are not real resources. Neither designer performs ResourceManager lookups.

## Callers and Rust mapping

- MainForm.cs blob `9ad747826f6641ef3075462ba259e7788d59559d`: after `plugin.Load(...).ToArray()`, a non-empty error array is assigned to ErrorMessageBox.Errors and shown modally. Message is not assigned in this call path. Load exceptions follow separate DEVELOPER/release handling.
- Repository-wide search found no InviteMessageBox, ShowInviteWarning or DontShowThisAgain reference. Invocation and persistence semantics are therefore unknown, not implemented facts.
- Rust currently has no portable dialog or clipboard adapter corresponding to these forms. A future implementation should use an ordered owned error list and a fallible host clipboard capability; it must not block async execution on clipboard/UI calls. Invite warning state must not be persisted until the source owner and storage semantics are established.
- No Rust implementation or tests are claimed for these two dialogs.
