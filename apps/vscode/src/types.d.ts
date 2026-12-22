// Templates are bundled as text by esbuild.
declare module '*.html' {
  const content: string
  export default content
}
