; ModuleID = 'main_128_byte_reg/test.c'
source_filename = "main_128_byte_reg/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.foo = type { i64, i64 }

@__const.create_foo.ret = private unnamed_addr constant %struct.foo { i64 42, i64 24 }, align 8

; Function Attrs: noinline nounwind optnone uwtable
define dso_local { i64, i64 } @create_foo() #0 !dbg !10 {
  %1 = alloca %struct.foo, align 8
  call void @llvm.dbg.declare(metadata ptr %1, metadata !19, metadata !DIExpression()), !dbg !20
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %1, ptr align 8 @__const.create_foo.ret, i64 16, i1 false), !dbg !20
  %2 = load { i64, i64 }, ptr %1, align 8, !dbg !21
  ret { i64, i64 } %2, !dbg !21
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !22 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca %struct.foo, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  call void @llvm.dbg.declare(metadata ptr %6, metadata !33, metadata !DIExpression()), !dbg !34
  %7 = call { i64, i64 } @create_foo(), !dbg !35
  %8 = getelementptr inbounds { i64, i64 }, ptr %6, i32 0, i32 0, !dbg !35
  %9 = extractvalue { i64, i64 } %7, 0, !dbg !35
  store i64 %9, ptr %8, align 8, !dbg !35
  %10 = getelementptr inbounds { i64, i64 }, ptr %6, i32 0, i32 1, !dbg !35
  %11 = extractvalue { i64, i64 } %7, 1, !dbg !35
  store i64 %11, ptr %10, align 8, !dbg !35
  %12 = getelementptr inbounds %struct.foo, ptr %6, i32 0, i32 0, !dbg !36
  %13 = load i64, ptr %12, align 8, !dbg !36
  %14 = getelementptr inbounds %struct.foo, ptr %6, i32 0, i32 1, !dbg !37
  %15 = load i64, ptr %14, align 8, !dbg !37
  %16 = add nsw i64 %13, %15, !dbg !38
  %17 = trunc i64 %16 to i32, !dbg !39
  ret i32 %17, !dbg !40
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_128_byte_reg/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "62f777f534f21235622520e87af1823e")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "create_foo", scope: !1, file: !1, line: 6, type: !11, scopeLine: 6, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !18)
!11 = !DISubroutineType(types: !12)
!12 = !{!13}
!13 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "foo", file: !1, line: 1, size: 128, elements: !14)
!14 = !{!15, !17}
!15 = !DIDerivedType(tag: DW_TAG_member, name: "a", scope: !13, file: !1, line: 2, baseType: !16, size: 64)
!16 = !DIBasicType(name: "long", size: 64, encoding: DW_ATE_signed)
!17 = !DIDerivedType(tag: DW_TAG_member, name: "b", scope: !13, file: !1, line: 3, baseType: !16, size: 64, offset: 64)
!18 = !{}
!19 = !DILocalVariable(name: "ret", scope: !10, file: !1, line: 7, type: !13)
!20 = !DILocation(line: 7, column: 13, scope: !10)
!21 = !DILocation(line: 11, column: 2, scope: !10)
!22 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 14, type: !23, scopeLine: 14, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !18)
!23 = !DISubroutineType(types: !24)
!24 = !{!25, !25, !26}
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !28, size: 64)
!28 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !22, file: !1, line: 14, type: !25)
!30 = !DILocation(line: 14, column: 15, scope: !22)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !22, file: !1, line: 14, type: !26)
!32 = !DILocation(line: 14, column: 27, scope: !22)
!33 = !DILocalVariable(name: "ret", scope: !22, file: !1, line: 15, type: !13)
!34 = !DILocation(line: 15, column: 13, scope: !22)
!35 = !DILocation(line: 15, column: 19, scope: !22)
!36 = !DILocation(line: 16, column: 13, scope: !22)
!37 = !DILocation(line: 16, column: 21, scope: !22)
!38 = !DILocation(line: 16, column: 15, scope: !22)
!39 = !DILocation(line: 16, column: 9, scope: !22)
!40 = !DILocation(line: 16, column: 2, scope: !22)
